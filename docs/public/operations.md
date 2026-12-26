---
title: Operations and security
---
# Keep the trust boundary explicit

The foundation is a private, local service. It rejects non-loopback service bindings and remote database endpoints; it is not ready for exposure through a public proxy.

## Roles

- **Reader**: discovery, report and scoped metadata reads.
- **Author**: approved metadata mutations; cannot self-certify evidence.
- **Verifier**: independent evidence receipt admission within a trusted tuple.

Maintain distinct identities, expiry, and least privilege. The service authenticates each operation, including MCP requests. Secret material is operator-managed; never include it in documentation, source control, or model prompts.

A dedicated local database owner creates the schema, while an independent Viewer verifies the stored graph and receipt relations. Atomic snapshots and idempotent receipts enable safe readback after interruptions. If the database is inaccessible, report a failure rather than rely on potentially stale results.

## Operational checklist

1. Confirm an independently owned database and expected exact version.
2. Verify approved source digests and initial role grants.
3. Confirm health, scoped access and current snapshot.
4. Check idempotent reconciliation and version history after changes.
5. Exercise denied cross-tenant requests and database-unavailable behavior.
6. Retain evidence and stop the owned service cleanly when finished.

## Publication boundary

The documentation site is a static artifact only. It does not host or proxy the Atlas API, grant access to any database, publish raw research records, or expand the set of authorized components.

Review the actual database license and deployment terms before any broader offering. Production authentication, cross-site tenancy, upgrades, recovery testing and data completeness need a separate qualified implementation.
