#!/usr/bin/env node

import { init } from './commands/init';
import { preview } from './commands/preview';
import { validateCmd } from './commands/validate';
import { inspectCmd } from './commands/inspect';
import { listCmd } from './commands/list';
import { dev } from './commands/dev';
import { build } from './commands/build';
import { serve } from './commands/serve';

const args = process.argv.slice(2);
const command = args[0];

const commands: Record<string, (args: string[]) => Promise<void>> = {
  init,
  dev,
  preview,
  validate: validateCmd,
  inspect: inspectCmd,
  build,
  list: listCmd,
  serve,
};

async function main(): Promise<void> {
  if (!command || command === '--help' || command === '-h') {
    printHelp();
    return;
  }

  const handler = commands[command];
  if (!handler) {
    console.error(`Unknown command: ${command}`);
    printHelp();
    process.exit(1);
  }

  try {
    await handler(args.slice(1));
  } catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    console.error(`Error: ${message}`);
    process.exit(1);
  }
}

function printHelp(): void {
  console.log(`
particle - 3D world-building framework CLI

Usage: particle <command> [options]

Commands:
  init <name>              Scaffold a new particle world project
  dev                      Start dev server with hot reload
  preview <artifact>       Render artifact preview to PNG
  validate [artifact]      Run validation checks
  inspect <artifact>       Print artifact metadata
  build                    Compile for production
  list <type>              List particles, artifacts, or scenes
  serve                    Serve production build

Options:
  --help, -h               Show this help message
`);
}

main();
