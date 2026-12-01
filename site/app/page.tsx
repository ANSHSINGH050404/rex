import { Demo } from "./demo";
import { Share } from "./share";
import { readRelease, repository, targets } from "./release";

export default function Page() {
  const release = readRelease();
  const releases = `${repository}/releases`;

  return (
    <>
      <a className="skip" href="#main">Skip to content</a>
      <header className="header frame">
        <a className="brand" href="#" aria-label="Rex home"><span className="brand-icon">R</span> rex<span>.</span></a>
        <nav aria-label="Main navigation">
          <a href="#workflow">Workflow</a>
          <a href="#download">Downloads</a>
          <a href={repository}>GitHub</a>
        </nav>
      </header>

      <main id="main">
        <section className="hero frame">
          <div className="hero-text">
            <p className="eyebrow"><span className="signal" /> A DESKTOP WORKSPACE FOR OPENCODE</p>
            <h1>Pick up where<br className="wide-break" /> you left <em>off<span>.</span></em></h1>
            <p className="intro">Open a project, watch OpenCode work, and pick up the same thread tomorrow. Even when “one tiny change” turns into a two-day affair.</p>
            <div className="hero-actions"><a className="button primary" href="#download">{release ? "Download Rex" : "See downloads"}</a><a className="button secondary" href="#workflow">Play the story</a></div>
            <p className="platform-note">Windows x64 · Linux x64 · Apple Silicon</p>
          </div>
          <div className="art" aria-hidden="true">
            <div className="art-grid" />
            <div className="orbit orbit-one" /><div className="orbit orbit-two" /><div className="orbit orbit-three" />
            <div className="resume-mark"><span>R</span><i /></div>
            <span className="art-label">THREAD SAVED <b>●</b></span>
          </div>
        </section>

        <section className="workflow frame" id="workflow" aria-labelledby="story-title">
          <div className="section-heading">
            <p className="eyebrow">A VERY SMALL CHANGE</p>
            <h2 id="story-title">“It’s just <em>a button.”</em></h2>
            <p>Monday, 4:58 PM. A developer says the four most dangerous words in software.</p>
          </div>
          <Demo />
        </section>

        <section className="download frame" id="download" aria-labelledby="download-title">
          <div className="section-heading">
            <p className="eyebrow">{release ? `STABLE RELEASE / v${release.version}` : "FIRST RELEASE"}</p>
            <h2 id="download-title">Get Rex<span>.</span></h2>
            <p>{release ? "Choose the package for your machine." : "The first public builds are pending. Check GitHub for release announcements."}</p>
          </div>
          <div className="platforms">
            {targets.map((target) => (
              <article key={target.id}>
                <span className="architecture">{target.architecture} / {target.format}</span>
                <h3>{target.name}</h3>
                <p>{target.install}</p>
                {release && <a className="button primary" href={release.packages[target.id].url}>Download for {target.name}</a>}
              </article>
            ))}
          </div>
          <div className="requirements">
            <p>Before you launch Rex, <a href="https://opencode.ai/">install OpenCode</a>, sign in, and make sure Rex can find the <code>opencode</code> command.</p>
            <a href={release ? `${releases}/tag/v${release.version}` : releases}>{release ? "Release notes" : "GitHub Releases"}</a>
          </div>
        </section>
      </main>

      <footer className="footer frame">
        <a className="brand" href="#">rex<span>.</span></a>
        <Share />
        <a href={repository}>View on GitHub</a>
      </footer>
    </>
  );
}
