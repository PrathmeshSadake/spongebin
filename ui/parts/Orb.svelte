<script>
  // A drop of liquid around one number. Drawn per pixel on the graphics chip, so there are no lines or dots in it.
  import { onMount } from 'svelte'
  let { value, unit, note = '', size = 290, busy = false, active = true } = $props()
  let canvas
  let draw = $state(null)

  const vertex = 'attribute vec2 a; void main() { gl_Position = vec4(a, 0.0, 1.0); }'
  const fragment = `
    precision highp float;
    uniform vec2 res;
    uniform float t;

    // Simplex noise in 3D (Ashima Arts and Stefan Gustavson, MIT licence).
    vec4 permute(vec4 x) { return mod(((x * 34.0) + 1.0) * x, 289.0); }
    float noise(vec3 v) {
      const vec2 C = vec2(1.0 / 6.0, 1.0 / 3.0);
      vec3 i = floor(v + dot(v, C.yyy)), x0 = v - i + dot(i, C.xxx);
      vec3 g = step(x0.yzx, x0.xyz), l = 1.0 - g;
      vec3 i1 = min(g.xyz, l.zxy), i2 = max(g.xyz, l.zxy);
      vec3 x1 = x0 - i1 + C.xxx, x2 = x0 - i2 + C.yyy, x3 = x0 - 0.5;
      i = mod(i, 289.0);
      vec4 p = permute(permute(permute(i.z + vec4(0.0, i1.z, i2.z, 1.0)) + i.y + vec4(0.0, i1.y, i2.y, 1.0)) + i.x + vec4(0.0, i1.x, i2.x, 1.0));
      vec3 ns = vec3(0.285714285714, -0.928571428571, 0.142857142857);
      vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
      vec4 x_ = floor(j * ns.z), y_ = floor(j - 7.0 * x_);
      vec4 x = x_ * ns.x + ns.yyyy, y = y_ * ns.x + ns.yyyy, h = 1.0 - abs(x) - abs(y);
      vec4 b0 = vec4(x.xy, y.xy), b1 = vec4(x.zw, y.zw);
      vec4 s0 = floor(b0) * 2.0 + 1.0, s1 = floor(b1) * 2.0 + 1.0, sh = -step(h, vec4(0.0));
      vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy, a1 = b1.xzyw + s1.xzyw * sh.zzww;
      vec3 p0 = vec3(a0.xy, h.x), p1 = vec3(a0.zw, h.y), p2 = vec3(a1.xy, h.z), p3 = vec3(a1.zw, h.w);
      vec4 n = 1.79284291400159 - 0.85373472095314 * vec4(dot(p0, p0), dot(p1, p1), dot(p2, p2), dot(p3, p3));
      p0 *= n.x; p1 *= n.y; p2 *= n.z; p3 *= n.w;
      vec4 m = max(0.6 - vec4(dot(x0, x0), dot(x1, x1), dot(x2, x2), dot(x3, x3)), 0.0);
      m = m * m;
      return 42.0 * dot(m * m, vec4(dot(p0, x0), dot(p1, x1), dot(p2, x2), dot(p3, x3)));
    }

    void main() {
      vec2 p = (gl_FragCoord.xy / res - 0.5) * 2.0;
      float len = length(p);
      vec2 dir = p / max(len, 1e-4);
      float edge = 0.71 + 0.042 * noise(vec3(dir * 0.55, t * 0.16)) + 0.012 * noise(vec3(dir * 0.95, t * 0.2 + 9.0));
      float d = len / edge;

      // Height and slope of a rounded drop, bent by two slow, wide currents.
      float z = sqrt(max(1.0 - d * d, 0.0));
      vec2 q = p * 0.5;
      vec2 w1 = vec2(noise(vec3(q, t * 0.09)), noise(vec3(q + 5.2, t * 0.09)));
      vec2 w2 = vec2(noise(vec3(q + w1 * 0.38, t * 0.08 + 3.0)), noise(vec3(q + w1 * 0.38 + 8.3, t * 0.08 + 3.0)));
      float flow = 0.5 + 0.5 * noise(vec3(q * 0.9 + w2 * 0.42, t * 0.1 + 7.0));
      vec3 n = normalize(vec3(dir * d + w2 * 0.2, z + 0.2));

      vec3 deep = vec3(0.22, 0.075, 0.045), clay = vec3(0.851, 0.467, 0.341), pale = vec3(1.0, 0.78, 0.68);
      vec3 col = mix(deep, clay, smoothstep(0.05, 0.9, flow));
      float light = max(dot(n, normalize(vec3(-0.45, 0.65, 0.6))), 0.0);
      col *= 0.55 + 0.75 * light;
      col = mix(col, clay * 1.05, 0.55 * pow(1.0 - z, 2.2));
      col += pale * 0.42 * pow(light, 12.0);
      // Calm and darker in the middle, so the number stays easy to read.
      col *= mix(0.4, 1.0, smoothstep(0.0, 1.0, d));

      float body = 1.0 - smoothstep(1.0 - 3.5 / (res.x * 0.35), 1.0, d);
      float glow = 0.34 * exp(-5.5 * max(len - edge, 0.0) / 0.3) * (1.0 - smoothstep(0.82, 1.0, len));
      float grain = (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0;
      vec3 outc = col * body + clay * glow * (1.0 - body) + grain;
      gl_FragColor = vec4(outc, max(body, glow));
    }`

  onMount(() => {
    const px = Math.min(2, devicePixelRatio || 1)
    canvas.width = canvas.height = Math.round(size * px)
    const g = canvas.getContext('webgl', { alpha: true, antialias: false, premultipliedAlpha: true })
    if (!g) return // the plain gradient behind the canvas stays visible
    const part = (kind, text) => { const s = g.createShader(kind); g.shaderSource(s, text); g.compileShader(s); if (!g.getShaderParameter(s, g.COMPILE_STATUS)) console.error(g.getShaderInfoLog(s)); return s }
    const prog = g.createProgram()
    g.attachShader(prog, part(g.VERTEX_SHADER, vertex))
    g.attachShader(prog, part(g.FRAGMENT_SHADER, fragment))
    g.linkProgram(prog)
    if (!g.getProgramParameter(prog, g.LINK_STATUS)) return
    g.useProgram(prog)
    g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer())
    g.bufferData(g.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), g.STATIC_DRAW)
    const at = g.getAttribLocation(prog, 'a')
    g.enableVertexAttribArray(at)
    g.vertexAttribPointer(at, 2, g.FLOAT, false, 0, 0)
    const ut = g.getUniformLocation(prog, 't')
    g.uniform2f(g.getUniformLocation(prog, 'res'), canvas.width, canvas.height)
    draw = (t) => { g.uniform1f(ut, t); g.drawArrays(g.TRIANGLES, 0, 3) }
  })

  let t = 20, speed = 1
  $effect(() => {
    if (!active || !draw) return
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches
    let last = performance.now(), frame
    const step = (now) => {
      const dt = Math.min(0.05, (now - last) / 1000)
      last = now
      speed += ((busy ? 2.6 : 1) - speed) * Math.min(1, dt * 1.5) // speeds up and settles gently
      t += dt * speed
      draw(t)
      if (!still) frame = requestAnimationFrame(step)
    }
    frame = requestAnimationFrame(step)
    return () => cancelAnimationFrame(frame)
  })
</script>
<div class="orb" class:plain={!draw} style:width="{size}px" style:height="{size}px">
  <canvas bind:this={canvas} style:width="{size}px" style:height="{size}px" aria-hidden="true"></canvas>
  <div class="mid"><b class="num">{value}</b><span>{unit}</span>{#if note}<small>{note}</small>{/if}</div>
</div>
<style>
  .orb { position: relative; flex: none; color: #faf9f5; }
  .plain { background: radial-gradient(circle, #4a2015 0 20%, #d97757 62%, transparent 70%); }
  canvas { display: block; }
  .mid { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; text-shadow: 0 1px 10px rgb(20 20 19 / 0.45); }
  .mid b { font: 700 48px/1 var(--title); letter-spacing: -0.03em; }
  .mid span { font: 600 15px/1.5 var(--title); }
  .mid small { font-size: 12.5px; }
</style>
