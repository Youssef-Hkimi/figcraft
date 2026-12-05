# Plan: Google sign-in (Part 6)

Approved by the owner 2026-12-05. Built: app `src-tauri/src/auth.rs`, `ui/src/features/account/`,
SQL `docs/supabase-setup.sql`. Off until `apps/studcraft/.env.local` has the two values below.
The owner creates the online accounts; Claude creates none. Checked 2026-12-05 on supabase.com.

## The choice: Supabase Auth
- A ready-made sign-in service with Google built in, a Postgres database for the user list, and a
  standard desktop flow (PKCE). No server of our own to run.
- **Free plan:** 50,000 monthly active users, 500 MB database, 2 active projects. **A free project
  is paused after 1 week with no activity** (sign-ins count as activity; it wakes from the
  dashboard). "Session timeouts" (forcing sessions to end) are on the paid Pro plan only; on Free,
  sessions last until sign-out.
- Google sign-in itself is free. While Google's consent screen is in "Testing", only up to 100
  listed test users can sign in; "Publish app" lifts that (email and profile need no Google review).

## How it works in StudCraft
1. Welcome → **Sign in** (required, no skip) → Highlights → Connect agent → First project.
2. "Continue with Google" opens the browser at Supabase's Google sign-in with a one-time PKCE code.
   Google handles the password. The browser returns to a one-time `http://127.0.0.1:<port>/callback`
   address that StudCraft listens on, then StudCraft swaps the code for a session (RFC 8252
   loopback flow). No password or "forgot password" anywhere in StudCraft.
3. An unticked checkbox on that screen, "Send me StudCraft news and updates", is saved with the
   account.
4. The session (refresh token) is kept in **Windows Credential Manager**, never in a plain file, so
   StudCraft remembers the user and works offline. Online, it refreshes quietly; if Supabase says
   the session is no longer valid, StudCraft asks to sign in again.
5. Database: a `profiles` table (user id, email, sign-up date, news yes/no) filled by a trigger when
   an account is made; Row Level Security lets each user read and change only their own row.
   "Delete my account" calls a database function that deletes only the signed-in user.
6. Settings → Account: picture, email, the news switch, Sign out, Delete my account (with confirm).

## Keys
- The **Project URL** and **publishable (anon) key** are meant to be in apps (Supabase protects data
  with Row Level Security). Even so they go in a git-ignored file, `apps/studcraft/.env.local`,
  read at build time, never committed.
- The **Google client secret** goes only into the Supabase dashboard. The **service_role** key is
  never used by StudCraft and never leaves the dashboard.

## What the owner creates (exact steps follow in chat when the owner says yes)
1. A Supabase account and project.
2. A Google Cloud project with an OAuth consent screen and a "Web application" OAuth client whose
   redirect is `https://<project>.supabase.co/auth/v1/callback`.
3. Google turned on in Supabase with that client's ID and secret; redirect URL
   `http://127.0.0.1:*/callback` allowed (port wildcard to be tested on the real project).
4. The SQL I give run once in Supabase's SQL editor.
5. The Project URL and publishable key put into `.env.local`.

## Tests after it's built
Sign in, quit, reopen offline, sign out, sign in again, toggle news, delete a test account; a
screenshot of each screen.
