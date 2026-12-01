"use client";

import { useState } from "react";

export function Share() {
  const [status, setStatus] = useState("");

  async function share() {
    const url = window.location.origin + window.location.pathname;
    try {
      if (navigator.share) {
        await navigator.share({ title: "Rex", text: "Pick up where you left off.", url });
        return;
      }
      await navigator.clipboard.writeText(url);
      setStatus("Link copied.");
    } catch (error) {
      if (error instanceof DOMException && error.name === "AbortError") return;
      setStatus("Copy the page address to share Rex.");
    }
  }

  return (
    <div className="share">
      <button type="button" onClick={share}>Share Rex</button>
      <span role="status">{status}</span>
    </div>
  );
}
