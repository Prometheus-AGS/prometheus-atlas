BEGIN TRANSACTION;
LET $head = SELECT * FROM ONLY type::record('atlas_head',$head_key);
IF $head = NONE OR $head.tenant != $tenant OR $head.revision != $expected OR $head.digest != $prior { THROW 'stale catalog head' };
LET $existing = SELECT * FROM ONLY type::record('atlas_receipt',$receipt_key);
IF $existing != NONE { THROW 'existing request id' };
FOR $n IN $nodes {
    CREATE ONLY type::record('atlas_node',$n.key) CONTENT {tenant:$tenant, revision:$revision, logical_id:$n.logical_id, kind:$n.kind, payload:$n.payload};
};
FOR $e IN $edges {
    LET $from = type::record('atlas_node',$e.from);
    LET $to = type::record('atlas_node',$e.to);
    LET $edge = type::record('atlas_edge',$e.key);
    LET $source_row = SELECT * FROM ONLY $from;
    LET $target_row = SELECT * FROM ONLY $to;
    IF $source_row = NONE OR $target_row = NONE OR $source_row.tenant != $tenant OR $target_row.tenant != $tenant OR $source_row.revision != $revision OR $target_row.revision != $revision { THROW 'relation endpoint scope mismatch' };
    RELATE ONLY $from->$edge->$to SET tenant=$tenant, revision=$revision, logical_id=$e.logical_id, kind=$e.kind, payload=$e.payload;
};
FOR $e IN $evidence_rows {
    CREATE ONLY type::record('atlas_evidence',$e.key) CONTENT {tenant:$tenant,revision:$revision,logical_id:$e.logical_id,payload:$e.payload};
};
FOR $p IN $proof_rows {
    LET $subject = type::record('atlas_node',$p.subject);
    LET $evidence = type::record('atlas_evidence',$p.evidence_key);
    LET $proof = type::record('atlas_qualified_by',$p.key);
    LET $subject_row = SELECT * FROM ONLY $subject;
    LET $evidence_row = SELECT * FROM ONLY $evidence;
    IF $subject_row = NONE OR $evidence_row = NONE OR $subject_row.tenant != $tenant OR $evidence_row.tenant != $tenant OR $subject_row.revision != $revision OR $evidence_row.revision != $revision { THROW 'evidence endpoint scope mismatch' };
    RELATE ONLY $subject->$proof->$evidence SET tenant=$tenant,revision=$revision;
};
CREATE ONLY type::record('atlas_snapshot',$snapshot_key) CONTENT {tenant:$tenant,revision:$revision,digest:$digest,prior_digest:$prior,evidence:$evidence,reports:$reports,tombstones:$tombstones};
CREATE ONLY type::record('atlas_receipt',$receipt_key) CONTENT {tenant:$tenant,request_id:$request,revision:$revision,payload:$receipt};
LET $updated = UPDATE ONLY type::record('atlas_head',$head_key) SET revision=$revision,digest=$digest WHERE revision=$expected AND digest=$prior;
IF $updated = NONE { THROW 'stale catalog head' };
COMMIT TRANSACTION;
