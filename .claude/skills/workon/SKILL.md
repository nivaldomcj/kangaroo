---
name: workon
description: Take one step of Kangaroo's board (TODO.md) from its number to a change that is built, checked, reviewed and ready for the user to try. With --split it only splits the step into smaller ones. Use when the user types /workon <number> or /workon --split <number>, or asks in words to work on or split a step of the board ("do 1.2", "next").
argument-hint: "[--split] <number>"
---

# Work on a step of the board

`/workon <number>` works on a step until it is ready for the user. `/workon --split <number>` only splits it.

## Read first

Read the step in `TODO.md`, with the decisions and the notes that concern it. "Next" means the one named under "Now". A line can be days old: check what it claims before building on it. If the step isn't there or is done, say so and stop. The same if work on another step is still open in the tree; the smaller steps of one step belong together, and `--split` may always run.

## Split

A step that holds more than one result that can be tried by itself is split before any code. A small one isn't. With `--split`, split and stop: no branch, no code.

1. **Learn enough to split well,** changing nothing: the code, the old program, the machine it concerns.
2. **Write the smaller steps** under the step in `TODO.md`, one line each, numbered `<number>.1`, `<number>.2` and so on, in the order they will be done. Each ends in one result that can be seen or tested, says how it is known to be done, and names what needs the user (a yes, a licence, a look at the monitor). What isn't known yet is found out first. The last one is the close.
3. **Ask only what the user alone can answer,** all of it at once, each question with a recommendation. Write the answers on the step's line.
4. **Show the split** in a short list, and wait for the user's yes before any code. Numbers are never reused; a step no longer needed is marked "dropped", with the reason.

## Work

1. **Say in two or three sentences** what will be there afterwards and how the user will see it.
2. **Branch** from `main` as `task/<number>-<slug>`, unless the work already has a branch. The smaller steps share the branch of their step.
3. **Build it**, no more than the step needs. Ideas on the way go under "Maybe later", one line each. Logic without hardware gets a test, such as the bytes of a packet.
4. **Check:** run `scripts/check.sh` and read its output. "NOT RUN" is reported to the user, not passed over.
5. **Tick** a smaller step (`[x]`) as soon as what its line names as "done when" is proven, and write its date, its result and what later ones need to know there. If a part of that is still missing, leave it open and say on the line what is missing. The step itself stays open until `wrapup`: it is done only when it is reviewed and the user has seen it. If it was the last one, go on to the close. If the user named the whole step, go on with the next one. Otherwise tell the user the result and stop.

## Close

When only the close is left, or at once for a step without any:

1. **Review:** at least one round of the `review` skill on the whole change, then its fixes, then `scripts/check.sh` again.
2. **Hand over:** under "Now", write that the step is in the tree and what the user has to look at. Tell the user what to run, what to expect, what the review found, and what wasn't tested, the other computer above all.
3. **Stop.** Committing waits for the user's word.
