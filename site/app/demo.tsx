"use client";

import { useEffect, useState } from "react";

const scenes = [
  {
    label: "One tiny change", time: "MON / 4:58 PM", status: "Ready", tone: "setup",
    prompt: "Rename the Save button to Done. Tiny change.",
    reply: "I’ll find the button and check what depends on the label.",
    detail: ["Opened ~/code/checkout", "Started a thread"],
  },
  {
    label: "The plot twist", time: "MON / 4:59 PM", status: "Working", tone: "twist",
    prompt: "It’s just a button, right?",
    reply: "One button. Three translations. Eleven snapshots. The button has dependents.",
    detail: ["read: src/checkout.tsx", "search: translations and snapshots", "edit: button label and expectations"],
  },
  {
    label: "Go home", time: "MON / 5:01 PM", status: "Saved", tone: "saved",
    prompt: "Let’s look at the snapshots tomorrow.",
    reply: "The label is updated, the checks passed, and the thread is saved. Go home.",
    detail: ["test: checkout passed", "Saved thread locally"],
  },
  {
    label: "Tomorrow", time: "TUE / 9:04 AM", status: "Resumed", tone: "resume",
    prompt: "Good morning. Why does the button have dependents?",
    reply: "Because we assert its accessible name in eleven tests. I can walk you through them. Get coffee first.",
    detail: ["Reopened saved thread", "OpenCode session resumed"],
  },
];

const sceneDuration = 5500;

export function Demo() {
  const [scene, setScene] = useState(0);
  const [playing, setPlaying] = useState(false);
  const current = scenes[scene];

  useEffect(() => {
    if (!playing) return;
    const timer = window.setTimeout(() => {
      if (scene < scenes.length - 1) setScene(scene + 1);
      else setPlaying(false);
    }, sceneDuration);
    return () => window.clearTimeout(timer);
  }, [scene, playing]);

  return (
    <figure className="demo" aria-label="Interactive Rex workflow demo">
      <figcaption className="demo-head">
        <span><span className="signal" /> A VERY SMALL CHANGE · DEMO</span>
        <button className="play" type="button" onClick={() => {
          if (playing) setPlaying(false);
          else {
            if (scene === scenes.length - 1) setScene(0);
            setPlaying(true);
          }
        }}>
          {playing ? "Pause" : "Play demo"}
        </button>
      </figcaption>
      <div className="app-window">
        <aside className="app-sidebar" aria-hidden="true">
          <strong>rex<span>.</span></strong>
          <div className="folder">PROJECTS</div>
          <div className="project">checkout</div>
          <div className="thread">Rename Save</div>
          <div className="local"><span className="signal" /> OpenCode</div>
        </aside>
        <div className="app-area">
          <div className="app-top"><span>checkout / rename save</span><span className="run-state">{current.status}</span></div>
          <div className="scene" data-tone={current.tone} key={scene} aria-live={playing ? "off" : "polite"}>
            <p className="scene-time">{current.time}</p>
            <p className="prompt">{current.prompt}</p>
            <ul className="trace">{current.detail.map((line) => <li key={line}><span aria-hidden="true">›</span> {line}</li>)}</ul>
            <p className="reply">{current.reply}</p>
          </div>
          <div className="app-composer" aria-hidden="true">Message OpenCode <span>⌘</span></div>
        </div>
      </div>
      <div className="story-progress" aria-hidden="true">
        <span key={scene} className={playing ? "is-playing" : ""} style={{ width: `${((scene + 1) / scenes.length) * 100}%`, "--scene-duration": `${sceneDuration}ms` } as React.CSSProperties} />
      </div>
      <div className="chapters" role="group" aria-label="Demo scene">
        {scenes.map(({ label }, index) => (
          <button key={label} type="button" aria-pressed={index === scene} onClick={() => {
            setPlaying(false);
            setScene(index);
          }}><span>{String(index + 1).padStart(2, "0")}</span> {label}</button>
        ))}
      </div>
    </figure>
  );
}
