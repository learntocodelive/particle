export { wood, oak, pine, birch } from './wood';
export { metal, steel, aluminum, copper, gold } from './metal';
export { sand, fine as sandFine, coarse as sandCoarse, wet as sandWet } from './sand';
export { stone, granite, marble, limestone } from './stone';
export { glass, clear as glassClear, frosted as glassFrosted, tinted as glassTinted } from './glass';
export { plastic, matte as plasticMatte, glossy as plasticGlossy, rubber } from './plastic';
export { fabric, cotton, leather, silk } from './fabric';
export { composite, brick, concrete, water } from './composite';
export type { ParticleDefinition } from './types';

import { wood } from './wood';
import { metal } from './metal';
import { sand } from './sand';
import { stone } from './stone';
import { glass } from './glass';
import { plastic } from './plastic';
import { fabric } from './fabric';
import { composite } from './composite';

/** All standard particles in a single flat array. */
export const allParticles = [...wood, ...metal, ...sand, ...stone, ...glass, ...plastic, ...fabric, ...composite];
