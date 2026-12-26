#!/usr/bin/env python3
"""Convert an already approved curated source index to a typed Atlas import request.
No network, checkout crawling, implicit git trust or source execution.
For a new assessment verify committed bytes independently before invoking.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument("--tenant", required=True)
p.add_argument("--snapshot", type=int, required=True)
p.add_argument("--source", type=Path, default=Path("catalog/candidates/assessment-seed.json"))
p.add_argument("--request-id", required=True)
args = p.parse_args()
if not re.fullmatch(r"[a-zA-Z0-9_.-]{1,80}", args.tenant) or ".." in args.tenant:
    p.error("invalid tenant")
if args.snapshot < 0:
    p.error("invalid snapshot")
seed = json.loads(args.source.read_text())
nodes = []
edges = []
ids = {}
def provenance(repo,rev,path,sha):
    if not re.fullmatch(r"[a-f0-9]{64}",sha) or not re.fullmatch(r"[a-f0-9]{40,64}",rev) or any(i in ("", ".", "..") for i in path.split("/")):
        raise ValueError("source identity not pinned")
    return {"repository":repo,"revision":rev,"relative_path":path,"sha256":sha}
for item in seed["components"]:
    if not item["workingTreeDocumentMatchesRevision"]:
        raise ValueError("dirty/unmatched document")
    stable=f"{args.tenant}/{item['componentId']}"
    node_id=f"{stable}@{item['revision']}"
    ids[item["componentId"]]=node_id
    nodes.append({"id":node_id,"stable_id":stable,"tenant":args.tenant,"kind":"component","name":item["componentId"],
                  "version":item["revision"],"claim":"documented-candidate",
                  "source":provenance(item["repositorySlug"],item["revision"],item["sourceArtifact"],item["sourceSha256"]),
                  "capabilities":sorted(item["capabilities"]),"deployment_status":"unknown"})
    for description in sorted(set(item["capabilities"])):
        slug=re.sub(r"[^a-z0-9]+","-",description.lower()).strip("-")
        key=hashlib.sha256(description.encode()).hexdigest()[:12]
        cap_stable=f"{args.tenant}/{item['componentId']}-cap-{key}"
        cap_id=f"{cap_stable}@{item['revision']}"
        source=provenance(item["repositorySlug"],item["revision"],item["sourceArtifact"],item["sourceSha256"])
        nodes.append({"id":cap_id,"stable_id":cap_stable,"tenant":args.tenant,"kind":"capability",
                      "name":slug,"version":item["revision"],"claim":"documented-candidate","source":source,
                      "aliases":[description],"deployment_status":"unknown"})
        edges.append({"id":f"{args.tenant}/provides-{item['componentId']}-{key}","tenant":args.tenant,
                      "from":node_id,"to":cap_id,"relation":"provides","source":source})
for edge in seed["relationships"]:
    a,b=edge["sourceComponent"],edge["targetComponent"]
    key=hashlib.sha256((a+"\0"+b+"\0"+edge["relationship"]).encode()).hexdigest()[:24]
    # Design intended integration is informational source association, not hard dependency.
    edges.append({"id":f"{args.tenant}/assessment-edge-{key}","tenant":args.tenant,"from":ids[a],"to":ids[b],
                  "relation":"derived_from",
                  "source":provenance(edge["evidenceComponent"],edge["evidenceRevision"],edge["evidenceArtifact"],edge["evidenceSha256"])})
print(json.dumps({"request_id":args.request_id,"expected_revision":args.snapshot,"changes":[{"op":"import_manifest","nodes":nodes,"edges":edges}]},indent=2,sort_keys=True))
