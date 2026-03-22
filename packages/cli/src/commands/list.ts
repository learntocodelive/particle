export async function listCmd(args: string[]): Promise<void> {
  const type = args[0];
  if (!type || !['particles', 'artifacts', 'scenes'].includes(type)) {
    console.error('Usage: particle list <particles|artifacts|scenes>');
    process.exit(1);
  }
  console.log(`List ${type}:`);
  console.log(`  (Full implementation requires scanning project directory)`);
}
