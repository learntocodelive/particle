export async function validateCmd(args: string[]): Promise<void> {
  const artifactName = args[0];
  console.log(`Validate: ${artifactName || 'all artifacts'}`);
  console.log(`  (Full implementation requires loading artifact recipes from disk)`);
}
