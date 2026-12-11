// WebGPU renderer: one instanced quad per tile or sprite.
// Instance layout: rect (x, y, w, h in cell units), colour (rgba), sprite (-1 solid, 0 robot, 1 shelter, 2 ice).
// Sprites are multiplied by the colour: white keeps an emoji as is, a tint colours the white ice glyph.

export const FLOATS = 9;

const SHADER = /* wgsl */ `
struct U { grid: vec2f };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var atlas: texture_2d<f32>;

struct VOut {
  @builtin(position) pos: vec4f,
  @location(0) color: vec4f,
  @location(1) uv: vec2f,
  @location(2) sprite: f32,
};

@vertex fn vs(@builtin(vertex_index) vi: u32, @location(0) rect: vec4f, @location(1) color: vec4f, @location(2) sprite: f32) -> VOut {
  var corners = array<vec2f, 6>(vec2f(0, 0), vec2f(1, 0), vec2f(0, 1), vec2f(0, 1), vec2f(1, 0), vec2f(1, 1));
  let k = corners[vi];
  let p = rect.xy + k * rect.zw;
  var o: VOut;
  o.pos = vec4f(p.x / u.grid.x * 2.0 - 1.0, 1.0 - p.y / u.grid.y * 2.0, 0.0, 1.0);
  o.color = color;
  o.uv = vec2f((max(sprite, 0.0) + k.x) / 3.0, k.y);
  o.sprite = sprite;
  return o;
}

@fragment fn fs(i: VOut) -> @location(0) vec4f {
  let t = textureSample(atlas, samp, i.uv);
  if (i.sprite < 0.0) { return i.color; }
  return vec4f(t.rgb * i.color.rgb, t.a * i.color.a);
}
`;

export type Renderer = {
  resize(cols: number, rows: number, cssCell: number): void;
  draw(data: Float32Array<ArrayBuffer>, clear: GPUColor): void;
};

export async function createRenderer(canvas: HTMLCanvasElement): Promise<Renderer> {
  const adapter = await navigator.gpu?.requestAdapter();
  if (!adapter) throw new Error('WebGPU is not available');
  const device = await adapter.requestDevice();
  const ctx = canvas.getContext('webgpu')!;
  const format = navigator.gpu.getPreferredCanvasFormat();
  ctx.configure({ device, format, alphaMode: 'opaque' });

  const module = device.createShaderModule({ code: SHADER });
  const pipeline = device.createRenderPipeline({
    layout: 'auto',
    vertex: {
      module,
      entryPoint: 'vs',
      buffers: [{
        arrayStride: FLOATS * 4,
        stepMode: 'instance',
        attributes: [
          { shaderLocation: 0, offset: 0, format: 'float32x4' },
          { shaderLocation: 1, offset: 16, format: 'float32x4' },
          { shaderLocation: 2, offset: 32, format: 'float32' },
        ],
      }],
    },
    fragment: {
      module,
      entryPoint: 'fs',
      targets: [{
        format,
        blend: {
          color: { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha' },
          alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' },
        },
      }],
    },
  });
  const uniforms = device.createBuffer({ size: 16, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST });
  const sampler = device.createSampler({ magFilter: 'linear', minFilter: 'linear' });
  let instances = device.createBuffer({ size: 4096, usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST });
  let texture: GPUTexture | undefined;
  let bindGroup: GPUBindGroup | undefined;

  function buildAtlas(px: number) {
    const c = new OffscreenCanvas(px * 3, px);
    const g = c.getContext('2d')!;
    g.font = `${Math.floor(px * 0.78)}px "Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji", sans-serif`;
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    ['🤖', '🛖'].forEach((emoji, k) => g.fillText(emoji, px * (k + 0.5), px * 0.54));
    // shortcut: 𖢻 (U+168BB) needs a Bamum font (Ebrima on Windows, Noto Sans Bamum elsewhere); bundle one if other systems show boxes.
    g.font = `${Math.floor(px * 0.7)}px Ebrima, "Noto Sans Bamum", sans-serif`;
    g.fillStyle = '#fff';
    g.fillText('\u{168BB}', px * 2.5, px * 0.54);
    texture?.destroy();
    texture = device.createTexture({
      size: [px * 3, px],
      format: 'rgba8unorm',
      usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT,
    });
    device.queue.copyExternalImageToTexture({ source: c }, { texture }, [px * 3, px]);
    bindGroup = device.createBindGroup({
      layout: pipeline.getBindGroupLayout(0),
      entries: [
        { binding: 0, resource: { buffer: uniforms } },
        { binding: 1, resource: sampler },
        { binding: 2, resource: texture.createView() },
      ],
    });
  }

  return {
    resize(cols, rows, cssCell) {
      const dpr = devicePixelRatio || 1;
      canvas.style.width = `${cols * cssCell}px`;
      canvas.style.height = `${rows * cssCell}px`;
      canvas.width = Math.round(cols * cssCell * dpr);
      canvas.height = Math.round(rows * cssCell * dpr);
      device.queue.writeBuffer(uniforms, 0, new Float32Array([cols, rows, 0, 0]));
      buildAtlas(Math.max(16, Math.ceil(cssCell * dpr)));
    },
    draw(data, clear) {
      if (!bindGroup) return;
      if (data.byteLength > instances.size) {
        instances.destroy();
        instances = device.createBuffer({ size: data.byteLength * 2, usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST });
      }
      device.queue.writeBuffer(instances, 0, data);
      const encoder = device.createCommandEncoder();
      const pass = encoder.beginRenderPass({
        colorAttachments: [{ view: ctx.getCurrentTexture().createView(), clearValue: clear, loadOp: 'clear', storeOp: 'store' }],
      });
      pass.setPipeline(pipeline);
      pass.setBindGroup(0, bindGroup);
      pass.setVertexBuffer(0, instances);
      pass.draw(6, data.length / FLOATS);
      pass.end();
      device.queue.submit([encoder.finish()]);
    },
  };
}
