# Kangaroo: rules for agents

Small desk tools in the system tray, for its owner's two computers: a MacBook with Apple silicon and a Windows 11 laptop with an NVIDIA chip, which share one LG monitor. The first tool switches the monitor between them with a shortcut. The repository is public as a showcase; the program supports this desk and isn't meant to become generic.

Before any work, read `TODO.md` (the board) and `AGENTS.local.md` (notes about the machines). Both are local and never committed; a clone without them doesn't need them. An agent that reviews a change reads neither, and opens nothing in `.local/`: what it reads may leave this computer.

## Work

- `TODO.md` is the only board: no issues, and no pull requests just to keep track. Steps keep their numbers.
- One small step at a time. The user names the next one; never start one unasked, and don't add what the step doesn't need.
- A step is done when `scripts/check.sh` passes, new behaviour has tests where it can have them, at least one round of the `review` skill has read the change and its confirmed findings are fixed, and the user has seen it work.
- One branch per step (`task/<number>-<slug>`), squash-merged into `main`. Commit, merge and push only when the user says. Commits follow Conventional Commits, with a short body saying what changed and why: they are the changelog, and there is no file for it.

## The monitor

- It is an LG 29WK500-P. It takes its input over DDC/CI on LG's own code `0xF4`, and ignores the standard `0x60`.
- Send only the two confirmed packets, for HDMI 1 (`0x90`) and HDMI 2 (`0x91`), and exactly one write for each request. Never try other codes or values unless the user agreed to that very test.
- Never read the current input: the monitor doesn't answer reliably.
- That a write succeeded doesn't show that the monitor switched. Only the user, looking at it, can say so: send nothing before the user is there to look.

## Code

- All in Rust, with small libraries; no web view. A new dependency needs a reason, and a licence that is permissive.
- What differs between macOS and Windows stays in modules of its own. Both must pass clippy, whichever computer the change was made on.
- `rustfmt` formats, and warnings are errors. Every `unsafe` block says in a `SAFETY:` comment why it is sound.
- Comments are full sentences and say why, not what.
- A failure is logged with its reason, never swallowed: `log::line`, because a program started normally has no terminal.

## Public repository

- Nothing about our machines goes in a committed file: no addresses, accounts, network, paths in a home folder or serial numbers. It goes in `AGENTS.local.md`.
- Never copy, translate or adapt GPL code; the Python tool in the old repository is GPL. Code taken over from elsewhere keeps its licence notice and says where it came from.

## Skills

In `.claude/skills/`; an agent without skills reads their `SKILL.md` when a task matches.

- `workon`: one step of the board, from its number to a change ready for the user; with `--split` it only splits the step.
- `review`: other eyes on a change, Codex, Kimi and a Claude sub-agent at once, each finding verified before it is fixed.
- `wrapup`: the end of that step, when the user types `/wrapup`: commit, squash merge into `main`, push and board. An agent never starts it.
- `avoiding-unsafe-rust`: from Google, unchanged. Use it before writing or changing `unsafe` code, such as the calls to macOS and to NVIDIA's library. It names a companion skill, `unsafe-rust-review`, which isn't installed here.

Markdown is never hard-wrapped: one paragraph per line.
