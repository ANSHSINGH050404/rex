# Rex owns thread history

Rex persists its own threads and transcripts and links them to OpenCode sessions for continuation. This keeps the visible history available if a provider session disappears and lets Rex retain partial activity from interrupted runs. If the linked session is missing, Rex asks before starting a fresh session in the same thread, shows a session break in the transcript, and sends only the next prompt to the new session.

An embedded SQLite database keeps projects, threads, and transcript activity local and lets Rex save related changes together and recover unfinished runs on launch.
