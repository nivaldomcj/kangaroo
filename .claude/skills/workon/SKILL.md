---
name: workon
description: Take one step of Kangaroo's board (TODO.md) from its number to a change that is built, checked and ready for the user to try. Use when the user types /workon <number>, or asks in words to work on a step of the board ("do 1.2", "next").
argument-hint: "<number>"
---

# Work on a step of the board

1. **Read the step** in `TODO.md`, with the decisions and the notes that concern it. "Next" means the one named under "Now". If it holds more than one result that can be tried by itself, propose a split and wait for the user's answer.
2. **Say in two or three sentences** what will be there afterwards and how the user will see it. Ask only what the board, the code and a quick try can't answer.
3. **Branch** from `main` as `task/<number>-<slug>`, unless the work already has a branch.
4. **Build it**, no more than the step needs. Ideas on the way go under "Maybe later", one line each. Logic without hardware gets a test, such as the bytes of a packet.
5. **Check:** run `scripts/check.sh` and read its output. "NOT RUN" is reported to the user, not passed over.
6. **Hand over:** under "Now", write that the step is in the tree and what the user has to look at. Tell the user what to run, what to expect, and what wasn't tested, the other computer above all. Then stop: committing waits for the user's word.
