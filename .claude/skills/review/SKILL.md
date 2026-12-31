---
name: review
description: Have other eyes read a change of Kangaroo - OpenAI Codex, Kimi and a Claude sub-agent at once - then verify each finding against the code, fix what holds and ask the user only what the user must decide. Use at the close of every step before its commit, at least one round, or when the user says "review this".
argument-hint: "[--base <ref>] [--tool codex|kimi|claude]"
---

# Review with other eyes

Three reviewers read the same change, each without knowing what the others say, because they miss different things. A finding is a claim, not a fact: verifying it is the point of this skill.

It reviews the whole change since `main`, committed or not; `--base` names another start. `--tool` narrows the reviewers. You run the review and may read the board; the reviewers may not.

## Before

`scripts/check.sh` passes, so that nobody spends time on what a tool finds.

Codex and Kimi are outside services: what they read may leave this computer. So no reviewer works in the real tree. Make a copy, in a new folder outside the repository, called `<tmp>` below:

```bash
.claude/skills/review/copy.sh <tmp> [<base>]
```

It holds only public files, with the change as uncommitted work in `<tmp>/kangaroo` and as a patch in `<tmp>/change.patch`. If it says that nothing changed, stop there.

## Run all three at once

Start them in one go, in the background, each in `<tmp>/kangaroo`. Don't name the real folder to any of them.

**Codex** takes no prompt together with a scope; it follows `AGENTS.md`.

```bash
cd <tmp>/kangaroo && codex review --uncommitted -c sandbox_mode="read-only" > <tmp>/codex.log 2>&1
```

**Kimi** gets the patch. `--agent-file` limits it to reading; never run it without, and never with `--yolo` or `--auto`.

```bash
cd <tmp>/kangaroo && kimi --agent-file .claude/skills/review/reviewer.md \
  -p "Review the change in <tmp>/change.patch. The repository here already contains it." \
  > <tmp>/kimi.log 2>&1
```

**Claude** is a sub-agent that starts cold, of a type that can't edit (`Plan`), not a fork. Give it the copy's folder, the patch, what the change is meant to do in two sentences, `.claude/skills/review/reviewer.md` as its instructions, and this: "Strictly read-only. Stay in this folder. Don't change, create or delete any file, also not through the shell. Don't build, and run nothing but commands that read."

If one isn't installed, isn't logged in or takes longer than 15 minutes, go on without it and say so. One reviewer is the least for a round.

## Verify

1. Put the same finding from several reviewers together, and note how many had it: that is the strongest sign there is.
2. For each finding read the code it means, and prove it where that is possible: a test that fails, a small program outside the repository. Look for a decision that settles it, in `AGENTS.md` or `TODO.md`.
3. Sort it: **fix** (a real defect or a broken rule), **close** (wrong, not part of this change, or decided otherwise, with the reason), or **ask** (only the user can decide).

What deserves extra care here: `unsafe` code and what is passed to the system (`avoiding-unsafe-rust`), anything that could send more or other bytes to the monitor, a failure that nobody would see, and private details in a public file. Never test a finding on the real monitor without the user.

## After

- Fix what has one sensible fix, with a test where one can catch it, and run `scripts/check.sh` again.
- Ask the open decisions all at once, each with a recommendation and who raised it.
- Report in a few lines: the findings of each reviewer, how many more than one had, what was fixed, what was closed and why. Put the result on the step's line in `TODO.md`.
- Another round is due when the fixes changed more than a few lines, otherwise only if the user wants one.
