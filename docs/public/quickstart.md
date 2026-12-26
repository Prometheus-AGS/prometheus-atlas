---
title: Local foundation walkthrough
---
# Start with a disposable local catalog

This guide describes the foundation candidate. It does not authorize running a new gate, writing production metadata or deploying a network service.

## Prerequisites

- Rust stable and the repository's committed Cargo lockfile.
- SurrealDB server **4.1.5**, dedicated to a disposable loopback database.
- A locally stored service configuration with scoped identity grants and independently reviewed sources.
- An approved synthetic catalog fixture.

Build the service from the repository with an authorized locked build:

```bash
cargo build --locked
```

Provision a fresh namespace and database with a dedicated service database identity. Provision a distinct Viewer for independent readback. Store configuration in a file with owner-only permissions. Use unique random grants with expiration; the file stores only bearer token digests, not the bearer token itself. Never reuse a production database.

Start the binary using a configuration filename supplied by your operator:

```bash
./target/debug/prometheus-atlas "$ATLAS_CONFIG"
```

The service configuration defines its loopback binding and database endpoint, namespace/database, dedicated database identity, allowed tenants, reader/author/verifier grants, trusted source entries and independently trusted evidence entries. The repository's internal operation guide contains the precise configuration schema; keep values outside the repository.

Set the local endpoint for the process you own, and use the public health route:

```bash
curl --fail "$ATLAS_URL/healthz"
```

Read the current catalog snapshot using a scoped local grant:

```bash
curl --fail -H "Authorization: Bearer $ATLAS_TOKEN" \
  "$ATLAS_URL/v1/catalog/snapshots/current"
```

These commands use environment variables that must be set securely by the operator; they contain no sample credentials. Prefer a private curl configuration or an approved client for actual grants to avoid process-list exposure.

Import reviewed metadata only as an authorized author. Once imported, pin the returned snapshot for your discovery and composition queries. See [the API](api.md) and [operating boundaries](operations.md).

Stop only the processes you started, and retain the actual test receipts under the appropriate private project controls.
