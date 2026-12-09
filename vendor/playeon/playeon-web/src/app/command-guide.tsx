"use client";

import {useState} from "react";
import {searchCommands} from "../lib/command-guide";
import styles from "./dashboard.module.css";

export function CommandGuide(){
 const [query,setQuery]=useState("");
 const results=searchCommands(query);
 return <section id="commands" className={styles.commandPanel} aria-labelledby="commands-title">
  <div className={styles.sectionHeading}><div><span className={styles.eyebrow}>LESS GUESSING. MORE LISTENING.</span><h2 id="commands-title">Your command toolkit</h2></div><span className={styles.outlineBadge}>TELEGRAM COMMANDS</span></div>
  <p className={styles.guideIntro}>Type these in Telegram—not here. This guide does not send messages or change playback. Group prefixes and permissions can differ.</p>
  <div className={styles.searchRow}><label className={styles.searchLabel} htmlFor="command-search">Find a command<input id="command-search" type="search" value={query} onChange={event=>setQuery(event.target.value)} placeholder="Search pause, queue, room…" maxLength={160} autoComplete="off"/></label>{query&&<button type="button" className={styles.clearSearch} onClick={()=>setQuery("")}>Clear search</button>}</div>
  <p className={styles.resultCount} role="status" aria-live="polite">{results.length} {results.length===1?'command':'commands'} found</p>
  <div className={styles.commandGrid}>{results.map(command=><article key={command.name} className={styles.commandItem}><code>{command.usage}</code><p>{command.description}</p><small>{command.permission}</small></article>)}</div>
  {results.length===0&&<div className={styles.empty}><h3>No matching commands</h3><p>Try a shorter search, such as “room” or “play”. Nothing was sent to Telegram.</p><button type="button" className={styles.secondary} onClick={()=>setQuery("")}>Show all commands</button></div>}
  <div className={styles.helpGrid}>
   <details><summary>Why can’t I join from my browser?</summary><p>Rooms require signed Telegram identity and current access permission. Return to your bot and open its room link inside Telegram. Do not share authenticated room links.</p></details>
   <details><summary>Where are my clone bots?</summary><p>This dashboard is not connected to owner sign-in or bot registration yet. The clone workspace is intentionally unavailable, not an empty live account.</p></details>
   <details><summary>Does this control a voice chat?</summary><p>This deployment runs browser-room playback. Native Telegram voice-chat integration and switching between outputs are not connected to this dashboard.</p></details>
   <details><summary>What if playback does not start?</summary><p>Check room access, choose permitted media, and interact with the player to allow browser audio. A reachable dashboard alone does not prove that media playback is healthy.</p></details>
  </div>
 </section>;
}
