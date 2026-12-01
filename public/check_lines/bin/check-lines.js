#!/usr/bin/env node
import { runCli } from "../out/index.js"
process.exitCode = await runCli(process.argv.slice(2))
