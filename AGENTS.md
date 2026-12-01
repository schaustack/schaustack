# Agent Guide

This file is the bootstrap for the shared guide system.
The guides live in the generated `.contrib` directory, created by `pnpm install`.
Read `.contrib/invariants.md` first; those rules override every guide.
Then read `.contrib/index.md` and load only the guide for the current task.
If `.contrib` is missing, run `pnpm install` before continuing.
Keep this file minimal; put guide content in the guide system instead.
