DEFINE TABLE IF NOT EXISTS atlas_head SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_head TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_head TYPE int ASSERT $value >= 0;
DEFINE FIELD IF NOT EXISTS digest ON atlas_head TYPE string;
DEFINE INDEX IF NOT EXISTS atlas_head_tenant ON atlas_head FIELDS tenant UNIQUE;

DEFINE TABLE IF NOT EXISTS atlas_snapshot SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_snapshot TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_snapshot TYPE int ASSERT $value >= 0;
DEFINE FIELD IF NOT EXISTS digest ON atlas_snapshot TYPE string;
DEFINE FIELD IF NOT EXISTS prior_digest ON atlas_snapshot TYPE option<string>;
DEFINE FIELD IF NOT EXISTS evidence ON atlas_snapshot TYPE string;
DEFINE FIELD IF NOT EXISTS reports ON atlas_snapshot TYPE string;
DEFINE FIELD IF NOT EXISTS tombstones ON atlas_snapshot TYPE string;
DEFINE INDEX IF NOT EXISTS atlas_snapshot_scope ON atlas_snapshot FIELDS tenant, revision UNIQUE;

DEFINE TABLE IF NOT EXISTS atlas_node SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_node TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_node TYPE int;
DEFINE FIELD IF NOT EXISTS logical_id ON atlas_node TYPE string;
DEFINE FIELD IF NOT EXISTS kind ON atlas_node TYPE string ASSERT $value IN ['component','release','capability','contract','deployment','skill'];
DEFINE FIELD IF NOT EXISTS payload ON atlas_node TYPE string;
DEFINE INDEX IF NOT EXISTS atlas_node_scope ON atlas_node FIELDS tenant,revision,logical_id UNIQUE;

DEFINE TABLE IF NOT EXISTS atlas_edge SCHEMAFULL TYPE RELATION IN atlas_node OUT atlas_node ENFORCED;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_edge TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_edge TYPE int;
DEFINE FIELD IF NOT EXISTS logical_id ON atlas_edge TYPE string;
DEFINE FIELD IF NOT EXISTS kind ON atlas_edge TYPE string ASSERT $value IN ['provides','requires','implements','consumes','compatible_with','conflicts_with','targets','requires_skill','qualified_by','supersedes','derived_from'];
DEFINE FIELD IF NOT EXISTS payload ON atlas_edge TYPE string;
DEFINE INDEX IF NOT EXISTS atlas_edge_scope ON atlas_edge FIELDS tenant,revision,logical_id UNIQUE;

DEFINE TABLE IF NOT EXISTS atlas_receipt SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_receipt TYPE string;
DEFINE FIELD IF NOT EXISTS request_id ON atlas_receipt TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_receipt TYPE int;
DEFINE FIELD IF NOT EXISTS payload ON atlas_receipt TYPE string;
DEFINE INDEX IF NOT EXISTS atlas_receipt_scope ON atlas_receipt FIELDS tenant,request_id UNIQUE;

DEFINE TABLE IF NOT EXISTS atlas_evidence SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_evidence TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_evidence TYPE int;
DEFINE FIELD IF NOT EXISTS logical_id ON atlas_evidence TYPE string;
DEFINE FIELD IF NOT EXISTS payload ON atlas_evidence TYPE string;
DEFINE INDEX IF NOT EXISTS atlas_evidence_scope ON atlas_evidence FIELDS tenant,revision,logical_id UNIQUE;
DEFINE TABLE IF NOT EXISTS atlas_qualified_by SCHEMAFULL TYPE RELATION IN atlas_node OUT atlas_evidence ENFORCED;
DEFINE FIELD IF NOT EXISTS tenant ON atlas_qualified_by TYPE string;
DEFINE FIELD IF NOT EXISTS revision ON atlas_qualified_by TYPE int;
