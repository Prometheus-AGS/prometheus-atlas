#!/usr/bin/env python3
"""Bound one exact adopted packet. No implicit retry, install, inference or release."""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

ROOT=Path.cwd()
PHASE=ROOT/".kbd-orchestrator/phases/atlas-foundation"
E=PHASE/"evidence/b4"
CONTRACT=PHASE/"adopted-contract.json"
LIMIT_SECONDS=1200
LIMIT_RSS_KIB=8*1024*1024
LIMIT_DISK_KIB=12*1024*1024
CPU_PERCENT=400.0
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def proc_table():
    rows={}
    text=subprocess.check_output(["ps","-ax","-o","pid=,ppid=,pgid=,rss=,%cpu="],text=True)
    for line in text.splitlines():
        try:
            pid,ppid,pgid,rss,cpu=line.split();rows[int(pid)]=(int(ppid),int(pgid),int(rss),float(cpu))
        except ValueError:continue
    return rows
def owned(s,process):
    roots={process.pid}
    if (E/"owned-scratch").exists():
        path=Path((E/"owned-scratch").read_text()).resolve()
        if not path.name.startswith("atlas-vlbv-"):raise RuntimeError("scratch ownership")
        f=path/"state.json"
        if f.exists():
            s=json.loads(f.read_text())
            for kind in ("db","service"):
                if kind in s:roots.add(int(s[kind]["pid"]))
    return roots
def resource_sample(s,process):
    rows=proc_table();ids=owned(s,process); previous=None
    while previous!=ids:
        previous=set(ids)
        ids.update(pid for pid,(parent,group,_,_) in rows.items() if parent in ids or group in ids)
    rss=sum(rows[p][2] for p in ids if p in rows)
    cpu=sum(rows[p][3] for p in ids if p in rows)
    paths=[Path(s["targetDirectory"]),Path(s["buildDirectory"])]
    paths=list(dict.fromkeys(p.resolve() for p in paths))
    if (E/"owned-scratch").exists():
        p=Path((E/"owned-scratch").read_text()).resolve()
        if p.name.startswith("atlas-vlbv-"):paths.append(p)
    disk=0
    for p in paths:
        if p.is_dir():disk+=int(subprocess.check_output(["du","-sk",str(p)],text=True).split()[0])
    return rss,cpu,disk
def terminate(proc):
    if proc.poll() is None:
        os.killpg(proc.pid,signal.SIGTERM)
        try:proc.wait(timeout=5)
        except subprocess.TimeoutExpired:os.killpg(proc.pid,signal.SIGKILL);proc.wait(timeout=5)
def main():
    if len(sys.argv)!=2 or len(sys.argv[1])!=64:raise RuntimeError("pass exact approved adopted digest")
    c=json.loads(CONTRACT.read_text())
    digest=c["identity"]["contractDigest"]
    if digest!=sys.argv[1]:raise RuntimeError("contract identity mismatch")
    normalized=subprocess.check_output(["jq","-S","-c","del(.identity.contractDigest) | del(.identity.planRevision)",str(CONTRACT)])
    if hashlib.sha256(normalized).hexdigest()!=digest:raise RuntimeError("contract hash mismatch")
    E.mkdir(parents=True,exist_ok=True)
    if any((E/name).exists() for name in ["receipt.json","owned-scratch","b4-start.json"]):raise RuntimeError("prior run state: no blind retry")
    prior=PHASE/"evidence/b4-attempt1/receipt.json"
    if not prior.exists() or sha(prior)!="84d88e8feeb052c2ae0516028dc94cd03b7ec1aca720855bd82c9c2151a5f60d":raise RuntimeError("original failed receipt must remain byte exact")
    prior2=PHASE/"evidence/b4-attempt2/receipt.json"
    if not prior2.exists() or sha(prior2)!="ee3928ffa06adf5549a8509a508e99119fb86bd71278ca69eb9122aa82538f28":raise RuntimeError("second failed receipt must remain byte exact")
    prior3=PHASE/"evidence/b4-attempt3/receipt.json"
    if not prior3.exists() or sha(prior3)!="2c0106b091bd79af0454648a4a29d833904cb3ec96d3bd5b1cd7a8b74a2ce19f":raise RuntimeError("third blocked receipt must remain byte exact")
    retained=json.loads(prior3.read_text())
    successful={x["id"] for x in retained["commands"] if x["verdict"]=="PASS"}
    if not {"atlas-check","atlas-build","atlas-clippy","atlas-test"}<=successful:raise RuntimeError("cannot carry unverified compiler receipts")
    if subprocess.check_output(["git","diff","574d28cedfae5dacc84f36138dbfe021db4f571e","--","Cargo.toml","Cargo.lock","crates/","tests/vlbv/atlas_oracle.rs"],cwd=ROOT):raise RuntimeError("product or Rust oracle changed")
    meta=json.loads(subprocess.check_output(["cargo","metadata","--no-deps","--locked","--offline","--format-version","1"],cwd=ROOT))
    target=Path(meta["target_directory"]).resolve()
    build=Path(meta["build_directory"]).resolve()
    if target!=(ROOT/"target").resolve() or build!=Path("/Volumes/T7/rust/cargo-build/72/1d5b3cc9d7ac0d").resolve():raise RuntimeError("workspace build-directory identity mismatch")
    prior_binaries=PHASE/"evidence/observer-correction/verified-binaries.sha256"
    recorded={line.split()[1]:line.split()[0] for line in prior_binaries.read_text().splitlines()}
    for name in ("prometheus-atlas","atlas-oracle"):
        path=target/"debug"/name
        key=str(path.relative_to(ROOT))
        if not path.is_file() or recorded.get(key)!=sha(path):raise RuntimeError("prior build artifact identity mismatch")
    start=time.monotonic()
    receipt={"contractDigest":digest,"candidateCommit":subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip(),"startedAt":time.time(),"commands":[],"peakRssKiB":0,"peakDiskKiB":0,"peakCpuPercent":0,"verdict":"BLOCKED","attempt":"operator-approved-observer-only-continuation","priorReceiptSha256":sha(prior),"priorReplayReceiptSha256":sha(prior2),"priorFinalReceiptSha256":sha(prior3),"unchangedBuiltCandidate":"574d28cedfae5dacc84f36138dbfe021db4f571e","carriedBuildGates":sorted(successful.intersection({"atlas-check","atlas-build","atlas-clippy","atlas-test"})),"targetDirectory":str(target),"buildDirectory":str(build)}
    (E/"b4-start.json").write_text(json.dumps(receipt,indent=2))
    env={**os.environ,"CARGO_NET_OFFLINE":"true","CARGO_BUILD_JOBS":"4","RAYON_NUM_THREADS":"4","TOKIO_WORKER_THREADS":"4","CARGO_INCREMENTAL":"0","CARGO_PROFILE_DEV_DEBUG":"0"}
    commands=[cmd for cmd in c["boundaryPacket"]["commands"] if cmd["id"] not in {"atlas-check","atlas-build","atlas-clippy","atlas-test"}]
    failure=False
    current=None
    try:
        for cmd in commands:
            if failure:break
            if cmd["id"]=="atlas-cleanup":continue
            start_cmd=time.monotonic()
            log=E/(cmd["id"]+".log")
            with open(log,"xb") as out:
                current=subprocess.Popen(cmd["argv"],cwd=ROOT,env=env,stdout=out,stderr=subprocess.STDOUT,start_new_session=True)
                above_cpu=0
                reason=None
                while current.poll() is None:
                    if time.monotonic()-start>LIMIT_SECONDS:
                        reason="whole-packet timeout";terminate(current);break
                    rss,cpu,disk=resource_sample(receipt,current)
                    receipt["peakRssKiB"]=max(receipt["peakRssKiB"],rss)
                    receipt["peakDiskKiB"]=max(receipt["peakDiskKiB"],disk)
                    receipt["peakCpuPercent"]=max(receipt["peakCpuPercent"],cpu)
                    above_cpu=above_cpu+1 if cpu>CPU_PERCENT else 0
                    if rss>LIMIT_RSS_KIB or disk>LIMIT_DISK_KIB or above_cpu>=3:
                        reason="resource ceiling";terminate(current);break
                    time.sleep(2)
                code=current.wait()
            current=None
            expected=42 if cmd["kind"]=="negativeControl" else 0
            success=code==expected and reason is None
            receipt["commands"].append({"id":cmd["id"],"argv":cmd["argv"],"elapsedSeconds":round(time.monotonic()-start_cmd,2),"exit":code,"expected":expected,"logSha256":sha(log),"verdict":"PASS" if success else "BLOCKED" if reason or code==3 else "FAIL","reason":reason})
            (E/"receipt.json").write_text(json.dumps(receipt,indent=2))
            if not success:failure=True
        receipt["verdict"]="PASS" if not failure else receipt["commands"][-1]["verdict"]
    except Exception as err:
        receipt["verdict"]="BLOCKED";receipt["infrastructureError"]=type(err).__name__
        if current is not None:terminate(current)
    finally:
        if (E/"owned-scratch").exists():
            try:
                with open(E/"atlas-cleanup.log","xb") as out:
                    cleanup=subprocess.run(["bash","scripts/vlbv-atlas.sh","cleanup"],cwd=ROOT,env=env,stdout=out,stderr=subprocess.STDOUT,timeout=30)
                receipt["cleanupExit"]=cleanup.returncode
                if cleanup.returncode:receipt["verdict"]="BLOCKED"
            except Exception as cleanup_error:
                receipt["cleanupExit"]="BLOCKED:"+type(cleanup_error).__name__
                receipt["verdict"]="BLOCKED"
        else:receipt["cleanupExit"]="NOT_EXERCISED-before-start"
        observed=[]
        for path in sorted(E.glob("PA-V-*.json")):
            observed.append({"file":path.name,"sha256":sha(path),"observation":json.loads(path.read_text())})
        (E/"observations.json").write_text(json.dumps(observed,indent=2))
        all_scenarios={x["observation"]["scenario"] for x in observed if x["observation"]["mode"]=="scenario" and x["observation"]["result"]=="PASS"}
        all_negatives={x["observation"]["scenario"] for x in observed if x["observation"]["mode"]=="negative" and x["observation"]["result"]=="EXPECTED_MISMATCH"}
        expected={s["id"] for s in c["scenarioMatrix"]}
        if receipt["verdict"]=="PASS" and (all_scenarios!=expected or all_negatives!=expected):receipt["verdict"]="FAIL"
        receipt["elapsedSeconds"]=round(time.monotonic()-start,2)
        receipt["observationsSha256"]=sha(E/"observations.json")
        (E/"receipt.json").write_text(json.dumps(receipt,indent=2))
    print("Atlas B4:",receipt["verdict"], "commands:",len(receipt["commands"]), "elapsed:",receipt["elapsedSeconds"])
    return 0 if receipt["verdict"]=="PASS" else 1
if __name__=="__main__":sys.exit(main())
