// ============================
// Particle WebGPU Demo Renderer
// ============================

async function main() {
  const canvas = document.getElementById('canvas');
  const statsEl = document.getElementById('stats');
  const errorEl = document.getElementById('error');

  // Resize canvas to window
  canvas.width = window.innerWidth;
  canvas.height = window.innerHeight;
  window.addEventListener('resize', () => {
    canvas.width = window.innerWidth;
    canvas.height = window.innerHeight;
  });

  // Check WebGPU support
  if (!navigator.gpu) {
    errorEl.style.display = 'block';
    errorEl.innerHTML = '<h3>WebGPU Not Available</h3><p>This demo requires a browser with WebGPU support (Chrome 113+, Firefox 147+, Safari 26+).</p>';
    return;
  }

  const adapter = await navigator.gpu.requestAdapter();
  if (!adapter) {
    errorEl.style.display = 'block';
    errorEl.innerHTML = '<h3>No GPU Adapter</h3><p>Could not find a suitable GPU adapter.</p>';
    return;
  }

  const device = await adapter.requestDevice();
  const context = canvas.getContext('webgpu');
  const format = navigator.gpu.getPreferredCanvasFormat();

  context.configure({ device, format, alphaMode: 'premultiplied' });

  // ---- Generate demo geometry: a wooden bench ----
  const benchData = generateBench();

  // Create vertex buffer
  const vertexBuffer = device.createBuffer({
    size: benchData.vertices.byteLength,
    usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
  });
  device.queue.writeBuffer(vertexBuffer, 0, benchData.vertices);

  // Create index buffer
  const indexBuffer = device.createBuffer({
    size: benchData.indices.byteLength,
    usage: GPUBufferUsage.INDEX | GPUBufferUsage.COPY_DST,
  });
  device.queue.writeBuffer(indexBuffer, 0, benchData.indices);

  // ---- Shaders ----
  const shaderModule = device.createShaderModule({
    code: `
      struct Uniforms {
        mvp: mat4x4<f32>,
        lightDir: vec3<f32>,
        _pad1: f32,
        lightColor: vec3<f32>,
        _pad2: f32,
        ambientColor: vec3<f32>,
        _pad3: f32,
      };

      @group(0) @binding(0) var<uniform> u: Uniforms;

      struct VSIn {
        @location(0) position: vec3<f32>,
        @location(1) normal: vec3<f32>,
        @location(2) color: vec3<f32>,
      };

      struct VSOut {
        @builtin(position) position: vec4<f32>,
        @location(0) normal: vec3<f32>,
        @location(1) color: vec3<f32>,
      };

      @vertex fn vs(in: VSIn) -> VSOut {
        var out: VSOut;
        out.position = u.mvp * vec4<f32>(in.position, 1.0);
        out.normal = in.normal;
        out.color = in.color;
        return out;
      }

      @fragment fn fs(in: VSOut) -> @location(0) vec4<f32> {
        let n = normalize(in.normal);
        let light = normalize(u.lightDir);
        let diffuse = max(dot(n, light), 0.0);
        let lit = u.ambientColor + in.color * diffuse * u.lightColor;
        return vec4<f32>(lit, 1.0);
      }
    `,
  });

  // ---- Pipeline ----
  const pipeline = device.createRenderPipeline({
    layout: 'auto',
    vertex: {
      module: shaderModule,
      entryPoint: 'vs',
      buffers: [{
        arrayStride: 9 * 4, // 9 floats per vertex
        attributes: [
          { format: 'float32x3', offset: 0,      shaderLocation: 0 }, // position
          { format: 'float32x3', offset: 3 * 4,  shaderLocation: 1 }, // normal
          { format: 'float32x3', offset: 6 * 4,  shaderLocation: 2 }, // color
        ],
      }],
    },
    fragment: {
      module: shaderModule,
      entryPoint: 'fs',
      targets: [{ format }],
    },
    primitive: { topology: 'triangle-list', cullMode: 'back' },
    depthStencil: {
      format: 'depth24plus',
      depthWriteEnabled: true,
      depthCompare: 'less',
    },
  });

  // ---- Uniforms ----
  const uniformBuffer = device.createBuffer({
    size: 128, // 4x4 matrix + 3 vec4s
    usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
  });

  const bindGroup = device.createBindGroup({
    layout: pipeline.getBindGroupLayout(0),
    entries: [{ binding: 0, resource: { buffer: uniformBuffer } }],
  });

  // ---- Depth texture ----
  let depthTexture = device.createTexture({
    size: [canvas.width, canvas.height],
    format: 'depth24plus',
    usage: GPUTextureUsage.RENDER_ATTACHMENT,
  });

  // ---- Camera state ----
  let orbitTheta = 0.5;
  let orbitPhi = 0.8;
  let orbitDist = 3.0;
  let isDragging = false;
  let lastX = 0, lastY = 0;

  canvas.addEventListener('mousedown', e => { isDragging = true; lastX = e.clientX; lastY = e.clientY; });
  canvas.addEventListener('mousemove', e => {
    if (!isDragging) return;
    orbitTheta += (e.clientX - lastX) * 0.01;
    orbitPhi = Math.max(0.1, Math.min(Math.PI - 0.1, orbitPhi + (e.clientY - lastY) * 0.01));
    lastX = e.clientX; lastY = e.clientY;
  });
  canvas.addEventListener('mouseup', () => isDragging = false);
  canvas.addEventListener('mouseleave', () => isDragging = false);
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    orbitDist = Math.max(0.5, Math.min(20, orbitDist + e.deltaY * 0.005));
  }, { passive: false });

  // ---- Day/night cycle ----
  let dayTime = 0.35; // morning

  // ---- Render loop ----
  let frameCount = 0;
  let lastFpsTime = performance.now();
  let fps = 0;

  function frame() {
    // Resize depth texture if needed
    if (depthTexture.width !== canvas.width || depthTexture.height !== canvas.height) {
      depthTexture.destroy();
      depthTexture = device.createTexture({
        size: [canvas.width, canvas.height],
        format: 'depth24plus',
        usage: GPUTextureUsage.RENDER_ATTACHMENT,
      });
    }

    // Camera
    const target = [0, 0.25, 0];
    const eyeX = target[0] + orbitDist * Math.sin(orbitPhi) * Math.cos(orbitTheta);
    const eyeY = target[1] + orbitDist * Math.cos(orbitPhi);
    const eyeZ = target[2] + orbitDist * Math.sin(orbitPhi) * Math.sin(orbitTheta);

    const view = lookAt([eyeX, eyeY, eyeZ], target, [0, 1, 0]);
    const aspect = canvas.width / canvas.height;
    const proj = perspective(60 * Math.PI / 180, aspect, 0.01, 100);
    const mvp = multiply(proj, view);

    // Day/night
    dayTime = (dayTime + 0.00005) % 1;
    const sunAngle = dayTime * Math.PI * 2 - Math.PI / 2;
    const sunY = Math.sin(sunAngle);
    const sunX = Math.cos(sunAngle);
    const isDay = sunY > -0.1;
    const sunIntensity = isDay ? Math.max(0, sunY) : 0;

    // Upload uniforms
    const uniformData = new Float32Array(32);
    uniformData.set(mvp, 0);                          // mvp matrix (16 floats)
    uniformData[16] = sunX;                           // lightDir
    uniformData[17] = Math.max(0.1, sunY);
    uniformData[18] = 0.3;
    uniformData[19] = 0;                              // pad
    uniformData[20] = sunIntensity;                   // lightColor R
    uniformData[21] = sunIntensity * 0.95;
    uniformData[22] = sunIntensity * 0.85;
    uniformData[23] = 0;                              // pad
    uniformData[24] = isDay ? 0.15 + 0.15 * sunIntensity : 0.03; // ambient
    uniformData[25] = isDay ? 0.15 + 0.15 * sunIntensity : 0.03;
    uniformData[26] = isDay ? 0.2  + 0.2  * sunIntensity : 0.06;
    uniformData[27] = 0;                              // pad
    device.queue.writeBuffer(uniformBuffer, 0, uniformData);

    // Render
    const encoder = device.createCommandEncoder();
    const pass = encoder.beginRenderPass({
      colorAttachments: [{
        view: context.getCurrentTexture().createView(),
        clearValue: isDay
          ? { r: 0.4 + 0.2 * sunIntensity, g: 0.5 + 0.15 * sunIntensity, b: 0.7, a: 1 }
          : { r: 0.02, g: 0.02, b: 0.08, a: 1 },
        loadOp: 'clear',
        storeOp: 'store',
      }],
      depthStencilAttachment: {
        view: depthTexture.createView(),
        depthClearValue: 1.0,
        depthLoadOp: 'clear',
        depthStoreOp: 'store',
      },
    });

    pass.setPipeline(pipeline);
    pass.setBindGroup(0, bindGroup);
    pass.setVertexBuffer(0, vertexBuffer);
    pass.setIndexBuffer(indexBuffer, 'uint32');
    pass.drawIndexed(benchData.indexCount);
    pass.end();

    device.queue.submit([encoder.finish()]);

    // FPS
    frameCount++;
    const now = performance.now();
    if (now - lastFpsTime > 1000) {
      fps = frameCount;
      frameCount = 0;
      lastFpsTime = now;
      const timeStr = isDay ? 'Day' : 'Night';
      statsEl.textContent = `${fps} FPS | ${benchData.indexCount / 3} triangles | ${timeStr} (${(dayTime * 24).toFixed(1)}h)`;
    }

    requestAnimationFrame(frame);
  }

  requestAnimationFrame(frame);
}

// ---- Geometry generation (matches the Rust engine's generate_box) ----

function generateBench() {
  const vertices = [];
  const indices = [];
  let vertexOffset = 0;

  // Seat: 1.2 x 0.04 x 0.35 at y=0.45
  const seatColor = [0.545, 0.412, 0.078]; // wood #8B6914
  addBox(vertices, indices, 1.2, 0.04, 0.35, 0, 0.45, 0, seatColor, vertexOffset);
  vertexOffset += 24;

  // 4 legs: cylinder approximated as 8-sided prism, radius=0.025, height=0.41
  const legPositions = [
    [-0.5, 0.205, -0.12],
    [ 0.5, 0.205, -0.12],
    [-0.5, 0.205,  0.12],
    [ 0.5, 0.205,  0.12],
  ];
  for (const [lx, ly, lz] of legPositions) {
    const legVerts = addCylinder(vertices, indices, 0.025, 0.41, 8, lx, ly, lz, seatColor, vertexOffset);
    vertexOffset += legVerts;
  }

  // Ground plane
  const groundColor = [0.2, 0.35, 0.15]; // grass green
  addBox(vertices, indices, 4, 0.01, 4, 0, -0.005, 0, groundColor, vertexOffset);

  return {
    vertices: new Float32Array(vertices),
    indices: new Uint32Array(indices),
    indexCount: indices.length,
  };
}

function addBox(verts, idxs, w, h, d, ox, oy, oz, color, baseIdx) {
  const hx = w / 2, hy = h / 2, hz = d / 2;
  const faces = [
    // front (+Z)
    { n: [0,0,1],  v: [[-hx,-hy,hz],[hx,-hy,hz],[hx,hy,hz],[-hx,hy,hz]] },
    // back (-Z)
    { n: [0,0,-1], v: [[hx,-hy,-hz],[-hx,-hy,-hz],[-hx,hy,-hz],[hx,hy,-hz]] },
    // top (+Y)
    { n: [0,1,0],  v: [[-hx,hy,hz],[hx,hy,hz],[hx,hy,-hz],[-hx,hy,-hz]] },
    // bottom (-Y)
    { n: [0,-1,0], v: [[-hx,-hy,-hz],[hx,-hy,-hz],[hx,-hy,hz],[-hx,-hy,hz]] },
    // right (+X)
    { n: [1,0,0],  v: [[hx,-hy,hz],[hx,-hy,-hz],[hx,hy,-hz],[hx,hy,hz]] },
    // left (-X)
    { n: [-1,0,0], v: [[-hx,-hy,-hz],[-hx,-hy,hz],[-hx,hy,hz],[-hx,hy,-hz]] },
  ];

  let idx = baseIdx;
  for (const face of faces) {
    for (const v of face.v) {
      verts.push(v[0]+ox, v[1]+oy, v[2]+oz, face.n[0], face.n[1], face.n[2], color[0], color[1], color[2]);
    }
    idxs.push(idx, idx+1, idx+2, idx, idx+2, idx+3);
    idx += 4;
  }
}

function addCylinder(verts, idxs, radius, height, segments, ox, oy, oz, color, baseIdx) {
  const hy = height / 2;
  let idx = baseIdx;
  let vertCount = 0;

  // Side faces
  for (let i = 0; i < segments; i++) {
    const a1 = (i / segments) * Math.PI * 2;
    const a2 = ((i + 1) / segments) * Math.PI * 2;
    const c1 = Math.cos(a1), s1 = Math.sin(a1);
    const c2 = Math.cos(a2), s2 = Math.sin(a2);

    const v = [
      [c1*radius, -hy, s1*radius],
      [c2*radius, -hy, s2*radius],
      [c2*radius,  hy, s2*radius],
      [c1*radius,  hy, s1*radius],
    ];
    const n1 = [c1, 0, s1], n2 = [c2, 0, s2];

    verts.push(v[0][0]+ox, v[0][1]+oy, v[0][2]+oz, n1[0], n1[1], n1[2], color[0], color[1], color[2]);
    verts.push(v[1][0]+ox, v[1][1]+oy, v[1][2]+oz, n2[0], n2[1], n2[2], color[0], color[1], color[2]);
    verts.push(v[2][0]+ox, v[2][1]+oy, v[2][2]+oz, n2[0], n2[1], n2[2], color[0], color[1], color[2]);
    verts.push(v[3][0]+ox, v[3][1]+oy, v[3][2]+oz, n1[0], n1[1], n1[2], color[0], color[1], color[2]);

    idxs.push(idx, idx+1, idx+2, idx, idx+2, idx+3);
    idx += 4;
    vertCount += 4;
  }

  // Top cap
  const topCenter = idx;
  verts.push(ox, oy+hy, oz, 0, 1, 0, color[0], color[1], color[2]);
  idx++;
  vertCount++;
  for (let i = 0; i <= segments; i++) {
    const a = (i / segments) * Math.PI * 2;
    verts.push(Math.cos(a)*radius+ox, oy+hy, Math.sin(a)*radius+oz, 0, 1, 0, color[0], color[1], color[2]);
    idx++;
    vertCount++;
  }
  for (let i = 0; i < segments; i++) {
    idxs.push(topCenter, topCenter+1+i, topCenter+2+i);
  }

  // Bottom cap
  const botCenter = idx;
  verts.push(ox, oy-hy, oz, 0, -1, 0, color[0], color[1], color[2]);
  idx++;
  vertCount++;
  for (let i = 0; i <= segments; i++) {
    const a = (i / segments) * Math.PI * 2;
    verts.push(Math.cos(a)*radius+ox, oy-hy, Math.sin(a)*radius+oz, 0, -1, 0, color[0], color[1], color[2]);
    idx++;
    vertCount++;
  }
  for (let i = 0; i < segments; i++) {
    idxs.push(botCenter, botCenter+2+i, botCenter+1+i);
  }

  return vertCount;
}

// ---- Matrix math ----

function lookAt(eye, target, up) {
  const z = normalize(sub(eye, target));
  const x = normalize(cross(up, z));
  const y = cross(z, x);
  return [
    x[0], y[0], z[0], 0,
     x[1], y[1], z[1], 0,
     x[2], y[2], z[2], 0,
    -dot(x, eye), -dot(y, eye), -dot(z, eye), 1,
  ];
}

function perspective(fov, aspect, near, far) {
  const f = 1 / Math.tan(fov / 2);
  const nf = 1 / (near - far);
  return [
    f / aspect, 0, 0, 0,
    0, f, 0, 0,
    0, 0, (far + near) * nf, -1,
    0, 0, 2 * far * near * nf, 0,
  ];
}

function multiply(a, b) {
  const r = new Array(16).fill(0);
  for (let i = 0; i < 4; i++)
    for (let j = 0; j < 4; j++)
      for (let k = 0; k < 4; k++)
        r[i * 4 + j] += a[i * 4 + k] * b[k * 4 + j];
  return r;
}

function sub(a, b)       { return [a[0]-b[0], a[1]-b[1], a[2]-b[2]]; }
function cross(a, b)     { return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]; }
function dot(a, b)       { return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]; }
function normalize(v)    { const l = Math.sqrt(dot(v, v)); return l > 0 ? [v[0]/l, v[1]/l, v[2]/l] : [0,0,0]; }

main().catch(err => {
  document.getElementById('error').style.display = 'block';
  document.getElementById('error').innerHTML = `<h3>Error</h3><p>${err.message}</p>`;
  console.error(err);
});
