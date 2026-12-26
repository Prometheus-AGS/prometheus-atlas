import React from 'react';
import Layout from '@theme/Layout';
import Link from '@docusaurus/Link';
function AtlasGraph() {
  return <svg className="atlas-illustration" viewBox="0 0 440 310" role="img" aria-labelledby="graph-title graph-desc">
    <title id="graph-title">Atlas capability graph</title><desc id="graph-desc">A goal connects to a candidate, prerequisite, version and matching evidence.</desc>
    <g fill="none" stroke="var(--km-ember)" strokeWidth="2.5" strokeLinecap="round"><path d="M220 60V107M220 158V201M220 158L86 211M220 158L354 211"/></g>
    <g fill="var(--ifm-background-surface-color)"><rect x="143" y="10" width="154" height="50" rx="12"/><rect x="136" y="107" width="168" height="51" rx="12"/><rect x="18" y="211" width="135" height="54" rx="12"/><rect x="153" y="211" width="134" height="54" rx="12"/><rect x="287" y="211" width="135" height="54" rx="12"/></g>
    <g textAnchor="middle" fill="var(--ifm-font-color-base)" fontFamily="Space Grotesk, sans-serif" fontSize="15" fontWeight="600"><text x="220" y="40">Your goal</text><text x="220" y="138">Candidate</text><text x="85" y="242">Prerequisite</text><text x="220" y="242">Version</text><text x="355" y="242">Evidence</text></g>
    <text x="220" y="293" textAnchor="middle" fill="var(--ifm-font-color-base)" fontFamily="Roboto,sans-serif" fontSize="12">A plan that can explain its selections.</text>
  </svg>;
}
export default function Home() {return <Layout title="Capability intelligence for agentic planning" description="Documentation and theory for Prometheus Atlas, a versioned capability graph for agentic software planning.">
  <main>
    <section className="atlas-hero"><div className="atlas-hero-inner"><div>
      <div className="eyebrow">KnowMe · Prometheus Atlas</div>
      <h1>Build on what you already know.</h1>
      <p>Give an agent more than a list of libraries. Atlas maps capabilities, exact versions, dependencies, conflicts, and qualification evidence so a planner can make informed choices before writing code.</p>
      <p className="atlas-kicker">Discover. Compose. Verify. Keep the human goal in charge.</p>
      <div className="atlas-actions"><Link className="atlas-primary" to="/docs/">Explore the documentation</Link><Link className="atlas-secondary" to="/docs/theory/">Why a graph?</Link></div>
    </div><AtlasGraph/></div></section>
    <section className="atlas-section"><div className="eyebrow">Choose your path</div><h2>From understanding to implementation</h2><div className="atlas-grid">
      <Link className="atlas-tile" to="/docs/theory/"><h3>Understand the theory</h3><p>Why retrieval alone cannot establish dependency completeness or suitability.</p></Link>
      <Link className="atlas-tile" to="/docs/architecture/"><h3>Explore the architecture</h3><p>Typed graph, immutable snapshots, Rust interfaces, and scoped authority.</p></Link>
      <Link className="atlas-tile" to="/docs/quickstart/"><h3>Try the foundation</h3><p>Private local operation, API examples and safe catalog authoring.</p></Link>
    </div></section>
    <section className="atlas-section"><div className="atlas-status"><div className="eyebrow">Foundation evidence · December 2026</div><div className="atlas-metrics"><div><strong>7/7</strong>Behavior scenarios</div><div><strong>103</strong>Exact comparisons</div><div><strong>7/7</strong>Sensitivity controls</div></div>
      <p>Verified locally using synthetic data and an actual SurrealDB 4.1.5 server. Not production-certified; formal KBD closure remains open.</p><Link to="/docs/verification/">Understand the evidence and remaining limits →</Link></div></section>
  </main>
</Layout>}
