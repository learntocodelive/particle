export async function preview(args: string[]): Promise<void> {
  const artifactName = args[0];
  if (!artifactName) {
    console.error('Usage: particle preview <artifact-name> [--angles all] [--width N] [--height N]');
    process.exit(1);
  }

  const allAngles = args.includes('--angles') && args[args.indexOf('--angles') + 1] === 'all';
  const widthIdx = args.indexOf('--width');
  const heightIdx = args.indexOf('--height');
  const width = widthIdx >= 0 ? parseInt(args[widthIdx + 1], 10) : 512;
  const height = heightIdx >= 0 ? parseInt(args[heightIdx + 1], 10) : 512;

  console.log(`Preview: ${artifactName}`);
  console.log(`  Size: ${width}x${height}`);
  console.log(`  Angles: ${allAngles ? 'all 6 + perspective' : 'perspective'}`);
  console.log(`  (Full implementation requires loading artifact recipes from disk)`);
}
