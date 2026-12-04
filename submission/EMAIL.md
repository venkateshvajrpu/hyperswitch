# Submission email (reply on the SAME thread the assignment came from)

Keep it short — the repo, Loom, and self-scorecard are what they read. Fill the <…> placeholders.

---

**Subject:** (keep the existing thread subject — just reply)

Hi Rahul & Gaurav,

Here's my submission for the Payments Orchestrator take-home.

**Repo:** <public GitHub URL of your fork>
**Loom (≤3 min):** <loom url>
**Time spent:** <your honest hours>

**Custom logic:** Cost-aware routing — route each payment to the cheapest connector that clears a
min-success-rate floor, with graceful fallback to the most reliable connector and a JSON decision trace.

**Self-scorecard (my honest read):**
- Working demo: 19/25
- Routing logic depth: 17/20
- Test coverage: 13/15
- Code quality: 9/10
- Decision doc: 9/10
- Claude Code leverage: 9/10
- README: 9/10
- **Total: 85/100**
- Bonus claimed: none (trace is serialization-ready for the `/routing-trace` endpoint, not implemented)

**What I'd do with another 4 hours:** rebuild the router so the trace fires on a live payment; wire success
rates to a last-N-minutes Redis window; expose `GET /v1/payments/{id}/routing-trace`.

**What's hacky:** the custom trace is proven via tests + a trace demo and documented at the exact wiring seam,
but isn't yet emitted inside a live payment (recompiling the full router wasn't feasible on my laptop under the
time cap). Getting stock Hyperswitch to boot also needed four small onboarding fixes (all in one override file),
which I've documented.

One note on harness: I drove this entirely in Claude Code. The full session transcript is in the repo at
`submission/claude-code-transcript.txt`, and the `.claude/` directory and `WORKLOG.md` show the planning and
course-corrections.

Thanks for a genuinely fun brief.

<your name>

---

## Attach / include
- Claude Code transcript: already committed at `submission/claude-code-transcript.txt` (no separate attachment needed).
- Make sure the repo is **public** before sending.
