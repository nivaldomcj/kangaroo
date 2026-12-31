---
name: wrapup
description: Finish the step that workon left ready - commit it on its branch, squash-merge it into main, push main, and write the result on the board. Typing /wrapup is the user's word for all of it, for that one step, so only the user starts it.
disable-model-invocation: true
---

# Wrap up a finished step

`/wrapup` covers one step: its commit, its merge into `main` and the push of `main`. Don't ask again for any of them, and do nothing beyond them. When the user asks in words instead, do only what the words cover: "commit" is not "push".

1. **Look first.** The tree holds only this step's work. The change had its round of `review`. If anything changed since the last `scripts/check.sh`, run it again. If something is missing, say what and stop.
2. **Read what will be committed** (`git status`, `git diff`). The repository is public: no addresses, accounts, home folders or serial numbers, and none of the local files.
3. **Commit** with a Conventional Commits message: a short subject, and a body saying what changed and why. The history is the project's changelog, so write it for a reader who wasn't there. `git config user.email` must be GitHub's private address; a new clone doesn't have it yet.
4. **Merge:** after `git fetch`, squash the branch into `main` as one commit. If `main` moved meanwhile, bring it into the branch and check again first.
5. **Push** `main`, never by force, and only `main`: the branch stays local. If `main` holds commits of another step that weren't pushed, ask before taking them along.
6. **Board:** tick the step and what is left of its smaller ones, and move it to "Done" in `TODO.md` with its date, its commit and its result in a line or two, and set "Now" to the next step. Don't start that one.
7. **Tell the user** the commit and what was merged and pushed. If one of them failed, say exactly which.
