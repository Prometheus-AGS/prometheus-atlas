"""Independent scenario driver. Actual Atlas REST, rmcp client, separate Surreal Viewer.
No provider calls. Failure and sensitivity exits remain distinct.
"""
from __future__ import annotations
import base64
import hashlib
import json
import os
import pathlib
import secrets
import signal
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

ROOT = pathlib.Path.cwd()
EVIDENCE = ROOT / ".kbd-orchestrator/phases/atlas-foundation/evidence/b4"
POINTER = EVIDENCE / "owned-scratch"
REF = json.loads((ROOT / "catalog/candidates/cases/atlas-reference-expectations.json").read_text())
REFS = {s["id"]: s for s in REF["scenarios"]}
SOURCE_BYTES = b"Atlas isolated deterministic reference metadata v1"
SOURCE = {"repository":"fixture","revision":"synthetic-1","relative_path":"fixture.txt","sha256":hashlib.sha256(SOURCE_BYTES).hexdigest()}
INTENT = hashlib.sha256(b"fixture intent").hexdigest()
ENV = "isolated-mac"
FIX = "fixture-1"
TENANTS = ["alpha","beta","manage","version","evidence","scope"]
OBS = []
class Comparison(Exception): pass
class SensitivityMismatch(Comparison): pass

def compare(label, actual, expected):
    OBS.append({"label":label,"actual":actual,"expected":expected,"match":actual==expected})
    if actual != expected:
        raise Comparison(label)

def challenge(label,actual,known,wrong):
    # A valid baseline is mandatory, then deliberately alter just the expected fact.
    compare(label+" baseline",actual,known)
    try: compare(label+" false expected",actual,wrong)
    except Comparison as err: raise SensitivityMismatch(str(err)) from err

def write_secure(path, value):
    with os.fdopen(os.open(path, os.O_WRONLY|os.O_CREAT|os.O_TRUNC, 0o600),"w") as f:
        json.dump(value,f)

def port():
    with socket.socket() as s:
        s.bind(("127.0.0.1",0))
        return s.getsockname()[1]

def request(url, method="GET", data=None, headers=None, timeout=10):
    content = None if data is None else (data if isinstance(data,bytes) else json.dumps(data).encode())
    hdr = {"Accept":"application/json"}
    if content is not None: hdr["Content-Type"]="application/json"
    hdr.update(headers or {})
    req=urllib.request.Request(url,data=content,method=method,headers=hdr)
    try:
        with urllib.request.urlopen(req,timeout=timeout) as r:
            raw=r.read();return r.status,json.loads(raw) if raw else None
    except urllib.error.HTTPError as e:
        raw=e.read()
        try: body=json.loads(raw)
        except ValueError: body={"error":"non-json-denial"}
        return e.code,body

def token(s,tenant,role="reader"):return s["tokens"][tenant+"-"+role]
def api(s,tenant,path,method="GET",data=None,role="reader",expected=200):
    t=token(s,tenant,role) if role!="anonymous" else None
    status,body=request(s["url"]+path,method,data,{"Authorization":"Bearer "+t} if t else {})
    compare(method+" "+path.split("?")[0]+" status",status,expected)
    return body

def sql(s, statement, admin=False):
    user,password=("root",s["root_pw"]) if admin else ("viewer",s["viewer_pw"])
    h={"Authorization":"Basic "+base64.b64encode((user+":"+password).encode()).decode(),"Surreal-NS":"atlas_fixture","Surreal-DB":"atlas_fixture","Content-Type":"text/plain"}
    # HTTP Basic authentication defaults to root. Explicitly locate the database-scoped Viewer identity,
    # independently of the namespace/database against which the query executes.
    if not admin:
        h.update({"Surreal-Auth-NS":"atlas_fixture","Surreal-Auth-DB":"atlas_fixture"})
    code,result=request(s["db_url"]+"/sql","POST",statement.encode(),h)
    if code!=200 or not isinstance(result,list) or any(row.get("status")!="OK" for row in result):
        statuses=[row.get("status","unknown") for row in result if isinstance(row,dict)] if isinstance(result,list) else []
        OBS.append({"observer_error":{"http_status":code,"statement_statuses":statuses,"role":"owner-setup" if admin else "database-viewer"}})
        raise RuntimeError("independent DB command failed")
    return [row["result"] for row in result]

def mcp(s,tenant,name,args=None,operation="call",role="reader"):
    p=subprocess.run([str(ROOT/"target/debug/atlas-oracle")],input=json.dumps({"url":s["url"]+"/mcp","token":token(s,tenant,role),"name":name,"arguments":args or {},"operation":operation}),text=True,capture_output=True,timeout=15)
    if p.returncode!=0:raise RuntimeError("independent rmcp client failed: "+p.stderr[-300:])
    result=json.loads(p.stdout)
    if operation=="resource":return result
    return result.get("structuredContent"), bool(result.get("isError"))

def node(t,name,version="1.0.0",caps=(),kind="component",claim="documented-candidate",placement="local"):
    stable=f"{t}/{name}"
    return {"id":stable+"@"+version,"stable_id":stable,"tenant":t,"kind":kind,"name":name,"version":version,"claim":claim,"source":SOURCE,"capabilities":list(caps),"constraints":{"placement":placement},"license":"MIT"}
def edge(t,name,a,b,rel="requires",version=None,impacts=()):
    e={"id":f"{t}/{name}","tenant":t,"from":a["id"],"to":b["id"],"relation":rel,"source":SOURCE,"informational_requirements":list(impacts)}
    if version:e["version_req"]=version
    return e
def evidence(t,name,subjects,cls="qualified-fixture",outcome="pass",expires=None):
    return {"id":f"{t}/{name}","tenant":t,"subjects":sorted(n["id"] for n in subjects),"environment":ENV,"fixture":FIX,"sha256":hashlib.sha256(name.encode()).hexdigest(),"class":cls,"outcome":outcome,"source":SOURCE,"issued_at":1,"expires_at":expires}
def change(s,t,rev,id,changes,role="author",expected=200):
    return api(s,t,"/v1/catalog/changes","POST",{"request_id":id,"expected_revision":rev,"changes":changes},role,expected)
def import_graph(s,t,rev,id,nodes,edges):
    return change(s,t,rev,id,[{"op":"import_manifest","nodes":nodes,"edges":edges}])
def register(s,t,rev,id,e,role="verifier",expected=200):
    return api(s,t,"/v1/evidence/receipts","POST",{"request_id":id,"expected_revision":rev,"receipt":e},role,expected)
def head(s,t):
    # Trusted fixed fixture tenant names only.
    rows=sql(s,f"SELECT revision,digest FROM atlas_head WHERE tenant='{t}'")[0]
    if len(rows)!=1:raise RuntimeError("expected exactly one scoped head")
    return rows[0]
def db_counts(s,t):
    return [len(v) for v in sql(s, f"SELECT id FROM atlas_snapshot WHERE tenant='{t}'; SELECT id FROM atlas_receipt WHERE tenant='{t}'; SELECT id FROM atlas_edge WHERE tenant='{t}'; SELECT id FROM atlas_qualified_by WHERE tenant='{t}'")]
def query(rev,cap,placement=None,limits=None):
    q={"snapshot":rev,"required_capability_ids":[cap],"environment":ENV,"fixture":FIX}
    if placement:q["constraints"]={"placement":placement}
    if limits:q["limits"]=limits
    return q
def resolve(s,t,rev,cap,reqs=("REQ-1",),placement=None,limits=None):
    q=query(rev,cap,placement,limits);q.update(intent_digest=INTENT,approved_requirement_refs=list(reqs))
    return api(s,t,"/v1/compositions/resolve","POST",q)["report"]
def status(report):return report["disposition"]

def fixtures():
    t="alpha"; pos="same-practice-mac-studio"
    clinical=node(t,"clinical-appliance","design-0.1",["clinical-appliance"],placement=pos)
    boss=node(t,"bossfang","design-0.1",placement=pos)
    fhir=node(t,"fhir-r4","design-0.1",["demo-records"],placement=pos)
    db=node(t,"dedicated-local-postgres","design-0.1",placement=pos)
    uar=node(t,"uar","design-0.1",placement=pos)
    local=node(t,"local-inference","design-0.1",placement=pos)
    kratos=node(t,"ory-kratos","26.2.0",["e4-identity"])
    gate=node(t,"flint-gate","3685bf6")
    frf=node(t,"flint-realtime-fabric","ae26f45d",["e4-frf"])
    cycle1=node(t,"cycle-a",caps=["cycle"]);cycle2=node(t,"cycle-b")
    version_bad=node(t,"version-bad",caps=["version-bad"])
    deep=[node(t,f"hop-{i}",caps=["depth"] if i==0 else []) for i in range(10)]
    ae=[edge(t,"clinical-boss",clinical,boss),edge(t,"boss-fhir",boss,fhir,"consumes"),edge(t,"fhir-db",fhir,db),edge(t,"clinical-uar",clinical,uar),edge(t,"uar-inference",uar,local),edge(t,"identity",kratos,gate),edge(t,"frf",frf,gate),edge(t,"cycle-a",cycle1,cycle2),edge(t,"cycle-b",cycle2,cycle1),edge(t,"bad-version",version_bad,gate,version="exact:not-this")]
    ae.extend(edge(t,f"deep-{i}",deep[i],deep[i+1]) for i in range(9))
    alpha_nodes=[clinical,boss,fhir,db,uar,local,kratos,gate,frf,cycle1,cycle2,version_bad]+deep
    an=[evidence(t,"e4-positive",[kratos,gate],"isolated-synthetic"),evidence(t,"e4-negative",[gate,frf],"isolated-synthetic","fail")]
    v=node("version","demo-component",caps=["versioned"],claim="released")
    vnext=node("version","demo-component","1.1.0",["versioned"],claim="planned")
    ve=evidence("version","fixture-receipt-A",[v])
    stale=evidence("version","stale-receipt",[vnext],expires=2)
    e=node("evidence","demo-component",caps=["tuple"],claim="released")
    c=node("evidence","fixture-contract","1",kind="contract")
    other=node("evidence","unrelated-component",caps=["unrelated"],claim="released")
    oc=node("evidence","other-contract","1",kind="contract")
    ee=evidence("evidence","fixture-receipt-A",[e,c])
    oe=evidence("evidence","fixture-receipt-B",[other,oc])
    enext=node("evidence","demo-component","1.1.0",["tuple"],claim="planned")
    fail=evidence("evidence","fixture-fail-B",[enext,c],outcome="fail")
    revoked={**evidence("evidence","fixture-revoked-B",[enext,c],outcome="revoked"),"supersedes":fail["id"]}
    u=node("scope","uar",caps=["uar"])
    b=node("scope","boss-local",caps=["boss"])
    se=edge("scope","boss-requires-uar",b,u,impacts=["BOSS-FALLBACK-01"])
    return locals()

def start_proc(s,which):
    scratch=pathlib.Path(s["scratch"])
    if which=="db":
        env={"PATH":os.environ["PATH"],"HOME":os.environ["HOME"],"SURREAL_USER":"root","SURREAL_PASS":s["root_pw"]}
        cmd=["surreal","start","--bind",f"127.0.0.1:{s['db_port']}","surrealkv://"+str(scratch/"db")]
    else:
        env={"PATH":os.environ["PATH"],"HOME":os.environ["HOME"]}
        cmd=[str(ROOT/"target/debug/prometheus-atlas"),str(scratch/"config.json")]
    with open(scratch/(which+".log"),"ab") as log:
        proc=subprocess.Popen(cmd,env=env,stdout=log,stderr=log,start_new_session=True)
    fingerprint=subprocess.check_output(["ps","-p",str(proc.pid),"-o","lstart=","-o","command="],text=True).strip()
    s[which]={"pid":proc.pid,"fingerprint":fingerprint}
    write_secure(scratch/"state.json",s)
    for _ in range(100):
        if proc.poll() is not None:raise RuntimeError(which+" exited during startup")
        try:
            endpoint=s["db_url"]+"/health" if which=="db" else s["url"]+"/healthz"
            with urllib.request.urlopen(endpoint,timeout=1) as r:
                if r.status==200:return
        except (OSError,urllib.error.URLError):pass
        time.sleep(0.15)
    raise RuntimeError(which+" readiness timeout")

def stop_proc(s,which):
    entry=s.get(which)
    if not entry:return
    pid=entry["pid"]
    candidate=subprocess.run(["ps","-p",str(pid),"-o","lstart=","-o","command="],capture_output=True,text=True)
    if candidate.returncode==0:
        if candidate.stdout.strip()!=entry["fingerprint"]:raise RuntimeError("owned process fingerprint mismatch")
        os.kill(pid,signal.SIGTERM)
        for _ in range(100):
            q=subprocess.run(["ps","-p",str(pid),"-o","stat="],capture_output=True,text=True)
            if q.returncode or "Z" in q.stdout: break
            time.sleep(0.1)
        else:raise RuntimeError("owned process did not stop")
    s.pop(which,None);write_secure(pathlib.Path(s["scratch"])/"state.json",s)

def prepare():
    EVIDENCE.mkdir(parents=True,exist_ok=True)
    if POINTER.exists():raise RuntimeError("existing run pointer; reconcile before start")
    scratch=pathlib.Path(tempfile.mkdtemp(prefix="atlas-vlbv-")).resolve()
    os.chmod(scratch,0o700)
    POINTER.write_text(str(scratch));os.chmod(POINTER,0o600)
    a,b=port(),port()
    while a==b:b=port()
    s={"scratch":str(scratch),"db_port":a,"db_url":f"http://127.0.0.1:{a}","url":f"http://127.0.0.1:{b}","root_pw":secrets.token_hex(24),"service_pw":secrets.token_hex(24),"viewer_pw":secrets.token_hex(24),"tokens":{}}
    f=fixtures(); grants=[]
    for t in TENANTS:
        for role in ("reader","author","verifier","expired"):
            key=t+"-"+role; tok=secrets.token_hex(32);s["tokens"][key]=tok
            grants.append({"tenant":t,"subject":key,"role":"reader" if role=="expired" else role,"token_sha256":hashlib.sha256(tok.encode()).hexdigest(),"expires_at":1 if role=="expired" else int(time.time())+3600})
    trust={x["id"]:x for x in f["an"]+[f["ve"],f["stale"],f["ee"],f["oe"],f["fail"],f["revoked"]]}
    config={"bind":f"127.0.0.1:{b}","db_endpoint":f"127.0.0.1:{a}","namespace":"atlas_fixture","database":"atlas_fixture","db_user":"service","db_password":s["service_pw"],"tenants":TENANTS,"grants":grants,"trusted_sources":[SOURCE],"trusted_evidence":trust}
    write_secure(scratch/"config.json",config);write_secure(scratch/"state.json",s)
    start_proc(s,"db")
    sql(s,"DEFINE NAMESPACE atlas_fixture; USE NS atlas_fixture; DEFINE DATABASE atlas_fixture; USE DB atlas_fixture; DEFINE USER service ON DATABASE PASSWORD '"+s["service_pw"]+"' ROLES OWNER; DEFINE USER viewer ON DATABASE PASSWORD '"+s["viewer_pw"]+"' ROLES VIEWER;",admin=True)
    start_proc(s,"service")
    import_graph(s,"alpha",0,"alpha-seed",f["alpha_nodes"],f["ae"])
    for i,e in enumerate(f["an"]):register(s,"alpha",1+i,"alpha-evidence-"+str(i),e)
    import_graph(s,"beta",0,"beta-seed",[node("beta","private-records","1",["demo-records"])],[])
    import_graph(s,"version",0,"version-seed",[f["v"]],[])
    register(s,"version",1,"version-proof",f["ve"])
    import_graph(s,"evidence",0,"evidence-seed",[f["e"],f["c"],f["other"],f["oc"]],[edge("evidence","tuple-contract",f["e"],f["c"]),edge("evidence","unrelated-contract",f["other"],f["oc"])])
    register(s,"evidence",1,"evidence-proof-a",f["ee"]);register(s,"evidence",2,"evidence-proof-b",f["oe"])
    import_graph(s,"scope",0,"scope-seed",[f["u"],f["b"]],[f["se"]])
    for i in range(10):
        n=node("manage",f"history-{i}",kind="contract")
        change(s,"manage",i,f"history-{i}",[{"op":"put_node","node":n}])
    print("isolated DB/service and synthetic fixtures prepared")

def read_state():
    scratch=pathlib.Path(POINTER.read_text()).resolve()
    if not scratch.name.startswith("atlas-vlbv-"):raise RuntimeError("invalid scratch ownership")
    return json.loads((scratch/"state.json").read_text())

def observed_paths(r):
    def name(x):return x.split("/",1)[1].split("@",1)[0]
    return sorted(f"{name(e['from'])} {e['relation']} {name(e['to'])}" for e in r["paths"])

def run_scenario(s, id, negative=False):
    f=fixtures();r=REFS[id]
    if id=="PA-V-01":
        q=query(3,"demo-records")
        http=api(s,"alpha","/v1/discovery","POST",q)
        mc,err=mcp(s,"alpha","find_capabilities",q);compare("MCP no error",err,False)
        compare("REST/MCP discovery parity",mc["items"],http)
        ids=[x["id"] for x in http]
        if negative:challenge("actual allowed IDs",ids,r["expectedIds"],[r["wrongOracle"]]);return
        compare("actual allowed IDs",ids,r["expectedIds"])
        compare("claim status",http[0]["claim"],r["expectedStatus"])
        compare("not falsely qualified",http[0]["status"],"CANDIDATE_NEEDS_QUALIFICATION")
        compare("scoped independent DB identities",sql(s,"SELECT VALUE logical_id FROM atlas_node WHERE tenant='alpha' AND revision=3 AND logical_id='alpha/fhir-r4@design-0.1'")[0],r["expectedIds"])
        before=head(s,"alpha");counts=db_counts(s,"alpha")
        api(s,"beta","/v1/components/alpha/fhir-r4@design-0.1?snapshot=1",expected=404)
        foreign=node("beta","foreign")
        change(s,"alpha",3,"foreign",[{"op":"put_node","node":foreign}],expected=403)
        api(s,"alpha","/v1/components?snapshot=3",role="expired",expected=401)
        api(s,"alpha","/mcp",role="anonymous",expected=401)
        compare("head unchanged",head(s,"alpha"),before);compare("counts unchanged",db_counts(s,"alpha"),counts)
    elif id=="PA-V-02":
        report=resolve(s,"alpha",3,"clinical-appliance",placement=r["requiredPlacement"])
        expected=sorted([r["wrongOracle"] if p=="fhir-r4 requires dedicated-local-postgres" else p for p in r["expectedDirectedPath"]]) if negative else sorted(r["expectedDirectedPath"])
        if negative:challenge("clinical directed paths",observed_paths(report),sorted(r["expectedDirectedPath"]),expected);return
        compare("clinical directed paths",observed_paths(report),expected)
        compare("clinical limited candidate",status(report),"CANDIDATE_NEEDS_QUALIFICATION")
        rows=sql(s,"SELECT in.logical_id AS origin,out.logical_id AS target,kind FROM atlas_edge WHERE tenant='alpha' AND revision=3")[0]
        pairs={(x["origin"],x["target"],x["kind"]) for x in rows}
        compare("all selected paths persisted",all((e["from"],e["to"],e["relation"]) in pairs for e in report["paths"]),True)
        identity=resolve(s,"alpha",3,"e4-identity");compare("identity exact observed receipt",identity["evidence_ids"],["alpha/e4-positive"]);compare("identity not production proof",status(identity),"CANDIDATE_NEEDS_QUALIFICATION")
        frf=resolve(s,"alpha",3,"e4-frf");compare("FRF exact negative tuple",status(frf),"BLOCKED")
        compare("cycle blocked",status(resolve(s,"alpha",3,"cycle")),"BLOCKED")
        compare("9-hop limit",status(resolve(s,"alpha",3,"depth")),"LIMIT_EXCEEDED")
        compare("version mismatch",status(resolve(s,"alpha",3,"version-bad")),"BLOCKED")
        compare("placement conflict",status(resolve(s,"alpha",3,"clinical-appliance",placement=r["forbiddenPlacement"])),"BLOCKED")
    elif id=="PA-V-03":
        old=resolve(s,"version",2,"versioned")
        if negative:challenge("qualified exact historic revision",old["selected"],["version/demo-component@1.0.0"],["version/demo-component@1.1.0"]);return
        compare("qualified exact historic revision",old["selected"],["version/demo-component@1.0.0"])
        compare("old status",status(old),"QUALIFIED_FOR_SCOPE")
        change(s,"version",2,"supersede",[{"op":"tombstone","id":f["v"]["id"]},{"op":"put_node","node":f["vnext"]}])
        register(s,"version",3,"stale-proof",f["stale"])
        new=resolve(s,"version",4,"versioned")
        compare("new planned status",status(new),"CANDIDATE_NEEDS_QUALIFICATION")
        compare("historical result retained",resolve(s,"version",2,"versioned"),old)
        compare("native old proof persisted",len(sql(s,"SELECT id FROM atlas_qualified_by WHERE tenant='version' AND revision=2")[0]),1)
    elif id=="PA-V-04":
        t="manage"; n=node(t,"demo-component",caps=["demo"]);c=node(t,"demo-capability","1",kind="capability")
        payload=[{"op":"put_node","node":n},{"op":"put_node","node":c},{"op":"put_edge","edge":edge(t,"demo-provides",n,c,"provides")}]
        if negative:
            receipts=sql(s,"SELECT request_id FROM atlas_receipt WHERE tenant='manage' AND request_id='create-demo'")[0]
            challenge("actual replay head and receipt count",[head(s,t)["revision"],len(receipts)],[r["newHead"],1],[r["newHead"]+1,2]);return
        compare("initial head",head(s,t)["revision"],r["initialHead"])
        receipt=change(s,t,10,"create-demo",payload)
        compare("after new head",head(s,t)["revision"],11)
        counts=db_counts(s,t);compare("exact replay receipt",change(s,t,10,"create-demo",payload),receipt)
        compare("exact replay head",head(s,t)["revision"],r["exactReplayHead"])
        compare("exact replay counts",db_counts(s,t),counts)
        compare("native relation and endpoints",[(x["origin"],x["target"],x["kind"]) for x in sql(s,"SELECT in.logical_id AS origin,out.logical_id AS target,kind FROM atlas_edge WHERE tenant='manage' AND revision=11")[0]],[(n["id"],c["id"],"provides")])
        change(s,t,10,"create-demo",payload[:-1],expected=409);change(s,t,10,"stale",payload,expected=409)
        change(s,t,11,"reader",payload,role="reader",expected=403)
        change(s,t,11,"foreign",[{"op":"put_node","node":node("beta","foreign")}],expected=403)
        bad=edge(t,"dangling",n,node(t,"missing"))
        change(s,t,11,"dangling",[{"op":"put_node","node":node(t,"partial-control")},{"op":"put_edge","edge":bad}],expected=400)
        malicious=node(t,"path");malicious["source"]={**SOURCE,"relative_path":"../secret"}
        change(s,t,11,"path",[{"op":"put_node","node":malicious}],expected=400)
        malicious["source"]={**SOURCE,"sha256":"0"*64}
        change(s,t,11,"hash",[{"op":"put_node","node":malicious}],expected=400)
        compare("no unintended mutations",db_counts(s,t),counts)
    elif id=="PA-V-05":
        t="manage";before=head(s,t);n="manage/demo-component@1.0.0"
        if negative:
            actual=api(s,t,"/v1/catalog/snapshots/11")
            challenge("owned restart snapshot digest",actual["digest"],before["digest"],"0"*64);return
        compare("owned database head",before["revision"],r["snapshotRevision"])
        rest=api(s,t,f"/v1/components/{n}?snapshot=11")
        mc,err=mcp(s,t,"get_component",{"snapshot":11,"id":n});compare("MCP get error",err,False);compare("REST/MCP node parity",mc,rest)
        resource=mcp(s,t,f"atlas://catalog/11/components/{n}",operation="resource")
        compare("resource parity",json.loads(resource["contents"][0]["text"]),rest)
        stop_proc(s,"service");stop_proc(s,"db");start_proc(s,"db");start_proc(s,"service")
        compare("independent readback after actual restart",head(s,t),before)
        compare("prior snapshot retained",api(s,t,f"/v1/components/{n}?snapshot=11"),rest)
        api(s,t,"/v1/components?snapshot=11",role="expired",expected=401)
        foreign,err=mcp(s,"beta","get_component",{"snapshot":1,"id":n});compare("foreign MCP denied",err,True);compare("no existence leak",foreign["error"],"NOT_FOUND")
        stop_proc(s,"db")
        api(s,t,"/healthz",expected=503)
        api(s,t,"/v1/components?snapshot=11",expected=503)
        start_proc(s,"db");stop_proc(s,"service");start_proc(s,"service")
        compare("post recovery head",head(s,t),before)
    elif id=="PA-V-06":
        t="evidence"
        if negative:
            out=resolve(s,t,4,"tuple");challenge("exact new tuple qualification",status(out),"CANDIDATE_NEEDS_QUALIFICATION","QUALIFIED_FOR_SCOPE");return
        old=resolve(s,t,3,"tuple");compare("old exact tuple",status(old),"QUALIFIED_FOR_SCOPE")
        unrelated=resolve(s,t,3,"unrelated");compare("unrelated",status(unrelated),"QUALIFIED_FOR_SCOPE")
        change(s,t,3,"replace-tuple",[{"op":"tombstone","id":"evidence/tuple-contract"},{"op":"tombstone","id":f["e"]["id"]},{"op":"put_node","node":f["enext"]},{"op":"put_edge","edge":edge(t,"tuple-contract-new",f["enext"],f["c"])}])
        compare("new tuple status",status(resolve(s,t,4,"tuple")),"CANDIDATE_NEEDS_QUALIFICATION")
        compare("unrelated exact tuple remains",status(resolve(s,t,4,"unrelated")),"QUALIFIED_FOR_SCOPE")
        compare("historical exact proof retained",resolve(s,t,3,"tuple"),old)
        counts=db_counts(s,t);forged={**f["fail"],"sha256":"0"*64}
        register(s,t,4,"forged",forged,expected=403)
        register(s,t,4,"wrong-role",f["fail"],role="reader",expected=403)
        compare("no unauthorized receipt effects",db_counts(s,t),counts)
        register(s,t,4,"negative-proof",f["fail"])
        compare("failed evidence blocks exact new tuple",status(resolve(s,t,5,"tuple")),"BLOCKED")
        register(s,t,5,"revoked-proof",f["revoked"])
        compare("revoked exact receipt blocks new tuple",status(resolve(s,t,6,"tuple")),"BLOCKED")
        compare("unrelated stays qualified after revocation",status(resolve(s,t,6,"unrelated")),"QUALIFIED_FOR_SCOPE")
    elif id=="PA-V-07":
        t="scope";before=head(s,t);c=db_counts(s,t)
        u=resolve(s,t,1,"uar",reqs=r["uarApprovedRequirementIds"])
        if negative:challenge("UAR required projection",u["required"],r["uarOnlyRequiredOutput"],r["uarOnlyRequiredOutput"]+r["bossApprovedRequirementIds"]);return
        compare("UAR required projection",u["required"],r["uarOnlyRequiredOutput"])
        compare("Boss informational impact",u["informational_impacts"],r["uarOnlyInformationalImpact"])
        b=resolve(s,t,1,"boss",reqs=r["bossApprovedRequirementIds"])
        compare("Boss approved projection",b["required"],r["bossOnlyRequiredOutput"])
        compare("contradictory intent blocked",status(resolve(s,t,1,"uar",placement="shared-cloud")),"BLOCKED")
        compare("unknown capability blocked",status(resolve(s,t,1,"invented")),"BLOCKED")
        compare("no catalog writes",head(s,t),before);compare("no effects",db_counts(s,t),c)
    else:raise RuntimeError("unknown adopted scenario")

def save(id,mode,result):
    EVIDENCE.mkdir(parents=True,exist_ok=True)
    file=EVIDENCE/f"{id}-{mode}.json"
    file.write_text(json.dumps({"scenario":id,"mode":mode,"result":result,"comparisons":OBS},indent=2))
def main():
    mode=sys.argv[1]
    if mode=="prepare":prepare();return 0
    s=read_state()
    if mode=="cleanup":
        stop_proc(s,"service");stop_proc(s,"db")
        # Preserve private fixture receipts and database scratch for troubleshooting; owned processes stopped.
        (EVIDENCE/"cleanup.json").write_text(json.dumps({"serviceStopped":True,"dbStopped":True}))
        return 0
    id=sys.argv[2]
    try:
        run_scenario(s,id,mode=="negative")
    except SensitivityMismatch as err:
        save(id,mode,"EXPECTED_MISMATCH")
        print("independent comparator mismatch:",err)
        return 42 if mode=="negative" else 1
    except Comparison as err:
        save(id,mode,"MISMATCH")
        print("unexpected baseline mismatch:",err)
        return 1
    except Exception as err:
        save(id,mode,"BLOCKED")
        print("infrastructure or unexpected error:",type(err).__name__)
        return 3
    save(id,mode,"PASS" if mode=="scenario" else "SENSITIVITY_NOT_DETECTED")
    return 0 if mode=="scenario" else 1
if __name__=="__main__":sys.exit(main())
