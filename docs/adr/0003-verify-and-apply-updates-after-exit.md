# Verify and apply updates after Rex exits

Rex verifies the signed release manifest with an embedded public key and checks the matching package hash before handing it to an installer or update helper. The user chooses when to restart, and the update waits until active runs finish or the user stops them. Updates preserve the existing SQLite data and keep the previous app launchable if replacement fails, with a manual download available when the install location cannot be updated safely.

Use a dedicated Ed25519 release key with an owner-held backup and access limited to the protected CI release environment. During a planned rotation, ship builds that trust both keys and continue providing signatures verifiable by older builds until they have a verified upgrade path.
