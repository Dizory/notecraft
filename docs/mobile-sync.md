# Personal sync and shared pages

Design proposal for the fork. No account is required to open a local notebook.
The existing Share screen exports a copy. A live invitation must be a separate,
explicit action. Nothing is uploaded when installing or updating the app.

## What the user does

1. On the PC, choose Sync in Options, enter a service URL or use the hosted
   service, sign in, and select notebooks. Preview the page count, total bytes,
   excluded sections and destination account. A new empty account never replaces
   a populated folder. Show a preview before associating an existing folder.
2. On Android, sign in to the same account, approve the new device on the PC
   or use the account recovery flow, and select notebooks for offline use.
   Download a verified snapshot and then request changes since that snapshot.
   Show independent states for Saved locally, Sending, Up to date, Offline
   with a pending count, and Needs attention. Tapping the state opens details.
3. On a page, choose Share > Invite to this page. Show the page title, included
   files and people. Choose a recipient and Can view or Can edit. Copy a
   one-use invitation link or show a QR code. A second confirmation is required
   for a new recipient. Sending the link is the owner's action.
4. The recipient signs in, sees who invited them and accepts. The page appears
   in Shared with me, with the owner and role visible. Both editors can type
   offline. While connected, show presence and optional selection colours.
   Undo applies to local edits. Leave and Make a private copy are separate.
5. The owner can change a role, revoke a link, remove a participant or stop
   sharing. Show that existing local copies cannot be recalled. On the next
   contact, preserve rejected offline edits as a private recovery copy, with
   an explanation and a way to export or discard it.

## Scope of a grant

| Operation | Owner | Editor | Viewer |
| --- | --- | --- | --- |
| Read current page and referenced assets | Yes | Yes | Yes |
| Change page content and add attachments | Yes | Yes | No |
| Move, delete or invite people | Yes | No | No |
| Read the notebook tree or previous private revisions | Yes | No | No |

Grant access to a page object. The initial publication contains only its current
state and referenced attachments, pictures and ink. Never serialize the whole
folder. Child pages, orphan files, local paths, private versions, backups,
recycle bin, search indexes and settings stay private. A link to another page
does not confer access. Warn before exposing internal link text or embedded
metadata. Do not publish password-protected sections in the first version.
An editor cannot unlock a read-only page. Account identity is independent of
the editable author label in File > Account.

Use a separate publication generation for a shared page. Seed it from a fresh
snapshot, excluding prior edit operations and deleted text. A new recipient
must not receive historical operations that reveal earlier private text.
When membership changes, issue a fresh snapshot and generation to remaining
members. Resolve pending edits against the old base before adopting the new
generation. Conflicting edits become local recovery copies.

## Responsibilities and storage

- Keep the [page contract](dom_serialization/page-model.md). HTML and CMGFM
  remain ordinary files. Keep page ID, title, box order and layout consistent
  with their existing representation. Derive a stable remote identity from an
  account namespace and an opaque object ID. Map it to the local NodeInfo.id
  and path. Detect missing or duplicate IDs before enabling sync. A move
  changes parent and order. A copy gets a new identity.
- Add a platform-neutral Rust sync crate. Use engine commands for user actions
  and the store for file access. One local coordinator per notebook serializes
  saves, source edits, tree mutations and remote imports through the existing
  [writer](../crates/store/src/coordination.rs). Do not rely on the UI
  [autosave queue](../crates/ui-egui/src/saver.rs) as a network log. It
  intentionally coalesces edits. Observe committed mutations from all clients.
- Keep a durable outbox, inbox cursor, applied operation IDs, base snapshots,
  object mapping and blob inventory in a private local database outside the
  synced folder. Write an intent with the expected base hash before a checked
  file replacement. Mark it complete only after verifying the output. On
  restart, reconcile intent, old hash and new hash. Reapply, acknowledge or
  preserve both copies if the current bytes match neither. Tag incoming writes
  to avoid upload loops. Recheck files after sleep or external modifications.
- Start with one self-hostable service, a relational database for users,
  devices, grants, invitations, object revisions and operation receipts, and
  private blob storage. The same protocol can serve a hosted deployment.
  No direct connection between phones is required. No dependency on a PC
  staying awake. Provide account deletion, export, storage quotas, backups
  and restore drills before hosting other people's data.
- The initial service is trusted with plaintext. Require encrypted transport
  and encrypted storage. Show this trust model before opt-in. End-to-end
  encryption needs a separate design for device keys, recovery, membership
  changes, attachment keys and client-side validation. Do not claim it for
  the first service.

## Protocol sketch

| Request | Behaviour |
| --- | --- |
| Register device | Create an independently revocable session after account approval. Store credentials in platform-protected storage. |
| Pull changes with an opaque cursor | Return authorized object events, moves and tombstones. An expired cursor triggers a fresh manifest comparison. |
| Commit operation | Include device, operation ID, generation, object, base revision, payload and blob manifest. Check role, generation, size and base inside the commit. Replaying a committed operation returns its receipt. |
| Create or redeem invitation | Bind a random, expiring, single-use token to a verified recipient, role and generation. Store a digest. Redeem atomically after authentication. Keep the token out of logs. |
| Open page stream | Authenticate and recheck membership on every update. Exchange state vectors and missing updates. Send presence separately with a short expiry. |
| Read or upload blob | Authorize against the specific page and publication. Stage uploads, verify sizes and hashes, then commit references. A blob hash alone grants no access. |

Use HTTPS for snapshots, receipts, polling and resumable files. A WebSocket
accelerates delivery while active. Persist before acknowledging. Reconnect with
backoff and jitter, and pull after resume. Android should schedule bounded
background transfers when permitted. Foreground refresh and a manual Sync now
action must work independently of background execution. Revoke active streams
and reject old generations at the service. When a device is offline, display
the last confirmed state and do not imply that revocation was received.

## Merge policy

**First delivery, personal devices.** Commit a page revision with a manifest
of immutable files. Stage files locally and verify their hashes before making
the revision visible. For two edits based on the same revision, automatically
combine independent changes only when both can be represented exactly.
Otherwise retain both revisions and offer a comparison with Keep both, Use
local and Use remote. Save a version before replacement. Never use device
clocks to pick the winner. Apply the same rule to a delete racing an edit.
Retain deletion records until devices have acknowledged or must rebootstrap.
Reject tree cycles. For concurrent moves keep one parent and offer recovery of
the alternative. Warn when another folder-sync tool also writes this folder.

**Live editing.** Prototype [Yrs](https://docs.rs/yrs/latest/yrs/) in Rust.
Use one document per shared page generation. Exchange incremental updates
and state vectors as in the [update protocol](https://docs.yjs.dev/api/document-updates).
Assign a distinct replica ID to each active writer. Do not merge raw HTML
or Markdown strings as the primary model. Represent stable block IDs, text
and marks, ordered containers, table cells and strokes. Translate positional
column and justification metadata on export. Persist the ID mapping with
the sync base, outside the user's portable page. Bind selections to relative
positions. Track local transaction origins for undo. Store blobs separately.

For simultaneous typing, merge text operations. For drawing, add strokes by ID
and erase observed stroke IDs. For incompatible structural edits, an external
editor changing the raw source, or concurrent replacement of the same file,
retain both versions. If a format cannot round-trip a feature, pause live
editing for that page with a visible explanation and offer revision sync.
Keep the full local editor available. Validate decoded updates and bound
resource use before accepting them. Compact the log only after testing that
a disconnected replica can resume or safely rebase from a retained snapshot.

## Delivery and release checks

1. Personal sync first. Two devices create, rename, move and edit while offline.
   Restart during an upload and during local replacement. Reorder and repeat
   messages. Verify equal page and asset hashes, no duplicate page and no loss
   when a file changed externally. Repeat with both formats and ink.
2. Add invitations and revision-based editing. Test an unrelated account,
   an expired or reused invitation, a viewer attempting a write, a revoked
   editor with pending changes, and requests for sibling objects, previous
   revisions and unrelated blobs. All unauthorized reads and writes must fail.
3. Enable live text after a two-editor convergence test with Cyrillic, emoji,
   combining characters, formatting, independent undo and reconnect. Verify
   no cursor or selection jump after remote insertion. Test conversion to
   and from each file format before enabling tables, ink and layout changes.
4. Exercise long offline periods, storage exhaustion, disabled background
   work, a restored server backup and device loss. Do not show Up to date
   until the server has acknowledged all local operations and the client
   has applied the remote cursor. Record queue length, timings and error
   classes locally without page text, filenames, tokens or invitation URLs.
