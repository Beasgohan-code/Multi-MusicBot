import Link from "next/link";
import {CommandGuide} from "./command-guide";
import styles from "./dashboard.module.css";

export default function Home() {
  const username = process.env.NEXT_PUBLIC_BOT_USERNAME ?? "";
  const botUrl = /^[A-Za-z][A-Za-z0-9_]{4,31}$/.test(username) ? `https://t.me/${username}` : null;
  return (
    <main className={styles.shell}>
      <a className={styles.skip} href="#workspace">Skip to workspace</a>
      <aside className={styles.sidebar} aria-label="Workspace navigation">
        <Link className={styles.brand} href="/" aria-label="MultiMusicBot home"><span className={styles.mark}>M</span>MultiMusicBot<span className={styles.beta}>TEST</span></Link>
        <span className={styles.navLabel}>YOUR WORKSPACE</span>
        <a className={styles.active} href="#workspace" aria-current="page">◈ &nbsp; Overview</a>
        <Link className={styles.navLink} href="/room">♫ &nbsp; Open player</Link>
        <a className={styles.navLink} href="#clones">▦ &nbsp; Clone workspace</a>
        <a className={styles.navLink} href="#commands">⌘ &nbsp; Commands</a>
        <a className={styles.navLink} href="#setup">⚙ &nbsp; Setup guide</a>
        <div className={styles.sidebarNote}><span className={styles.dot}/>Private test build<p>Account management is not connected. No private account data is shown here.</p></div>
      </aside>
      <section className={styles.content} id="workspace">
        <header className={styles.topbar}><span>Workspace <span className={styles.muted}>/ Overview</span></span><span className={styles.outlineBadge}>PERSONAL EVALUATION</span></header>
        <section className={styles.hero} aria-labelledby="welcome">
          <div className={styles.heroCopy}><span className={styles.eyebrow}>A SPACE TO LISTEN TOGETHER</span><h1 id="welcome">Your music. Your space.</h1><p>Bring your group into a shared listening room. Open the player through Telegram, then choose your lightweight 2D deck or immersive 3D lounge.</p><div className={styles.actions}>{botUrl ? <a className={styles.primary} href={botUrl} target="_blank" rel="noopener noreferrer">Open Telegram bot ↗</a> : <span className={styles.notice}>Set your bot username to enable Telegram access.</span>}<Link className={styles.secondary} href="/room">Open room entry →</Link></div><span className={styles.heroFoot}>Signed Telegram room access required · No public media browsing</span></div>
          <div className={styles.art} aria-hidden="true"><div className={styles.orbit}/><div className={styles.record}><span>M</span></div><div className={styles.sound}>{Array.from({length:17},(_,i)=><i key={i} style={{height:`${12+((i*19+7)%43)}px`}}/>)}</div><span className={styles.artLabel}>ROOM EXPERIENCE / 02 + 03</span></div>
        </section>
        <div className={styles.sectionHeading}><div><span className={styles.eyebrow}>CHOOSE YOUR EXPERIENCE</span><h2>One room. Two ways to feel it.</h2></div><span className={styles.muted}>Open a room to choose a view</span></div>
        <div className={styles.cards}>
          <article className={styles.card}><div className={styles.icon}>♫</div><span className={styles.pill}>LIGHTWEIGHT</span><h3>2D player</h3><p>A focused deck with playback controls, lyrics and your room queue. Designed for smaller screens and everyday listening.</p><Link className={styles.textLink} href="/room">Enter your room →</Link></article>
          <article className={styles.card}><div className={`${styles.icon} ${styles.violet}`}>✧</div><span className={styles.pill}>IMMERSIVE</span><h3>3D lounge</h3><p>A shared visual space for your group. Available inside an authorized room; performance depends on your device.</p><Link className={styles.textLink} href="/room">Enter your room →</Link></article>
        </div>
        <section id="clones" className={styles.clonePanel} aria-labelledby="clones-title"><div><span className={styles.eyebrow}>BOT MANAGEMENT</span><h2 id="clones-title">Clone workspace</h2><p>Manage independent bots, settings and permissions from one place.</p></div><span className={styles.pending}>Not connected</span><div className={styles.empty}><span aria-hidden="true">▦</span><h3>Your bot fleet belongs here</h3><p>Secure owner sign-in, bot registration and lifecycle controls are not wired to this dashboard yet. No bots have been loaded or counted.</p><button className={styles.disabled} disabled aria-describedby="clone-help">Connect a bot · unavailable</button><small id="clone-help">Do not paste bot tokens into this page or share them in chat.</small></div></section>
        <section id="setup" className={styles.setup} aria-labelledby="setup-title"><div><span className={styles.eyebrow}>GET STARTED</span><h2 id="setup-title">Your first listening session</h2><p>A private test group is the best place to begin.</p></div><ol><li><span>01</span><div><strong>Open your bot in Telegram</strong><p>Use /start, then /room in your test group.</p></div></li><li><span>02</span><div><strong>Join from the bot’s room link</strong><p>Telegram supplies signed identity data. A plain browser visit cannot replace it.</p></div></li><li><span>03</span><div><strong>Choose your room view</strong><p>Play authorized media and test controls with your group. This page does not verify live playback.</p></div></li></ol></section>
        <CommandGuide/>
        <footer className={styles.footer}><span>MultiMusicBot · private test workspace</span><span>Player based on <a href="https://github.com/playeon/playeon" target="_blank" rel="noopener noreferrer">Playeon</a> by Sushi / Playeon Project. Personal, non-commercial evaluation.</span></footer>
      </section>
    </main>
  );
}
