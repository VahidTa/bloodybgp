import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const wasmPath = path.join(__dirname, 'bloodybgp_video.wasm');
const outPath = path.resolve(__dirname, '../../docs/assets/bloodybgp-demo.mp4');
const scratchDir = '/Users/vahid/.gemini/antigravity-cli/brain/866cbb09-6696-4970-b805-f82a2648901c/scratch';
const audioPcmPath = path.join(scratchDir, 'bloodybgp-audio.s16le');

const totalFrames = 360;
const fps = 30;
const durationSec = totalFrames / fps;
const sampleRate = 44100;
const totalSamples = Math.round(sampleRate * durationSec);

fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.mkdirSync(scratchDir, { recursive: true });

const wasmBytes = fs.readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(wasmBytes, {});
const exports = instance.exports;

if (typeof exports.__wasm_call_ctors === 'function') {
  exports.__wasm_call_ctors();
}

const width = exports.frame_width() >>> 0;
const height = exports.frame_height() >>> 0;
const byteLen = width * height * 4;

const hasAudio = typeof exports.render_audio === 'function';
const pcmByteLen = totalSamples * 2;
let pcmPtr = 0;

const t0 = performance.now();

if (hasAudio) {
  pcmPtr = exports.blood_alloc(pcmByteLen, 16) >>> 0;
  if (pcmPtr !== 0) {
    const arc = exports.render_audio(sampleRate, totalSamples, pcmPtr, pcmByteLen);
    if (arc === 0) {
      const pcmView = new Uint8Array(exports.memory.buffer, pcmPtr, pcmByteLen);
      fs.writeFileSync(audioPcmPath, pcmView);
      console.log(`Synthesized ${(pcmByteLen / 1024).toFixed(1)} KiB PCM audio (${sampleRate} Hz mono, 120 BPM)`);
    } else {
      console.warn(`render_audio returned ${arc}; falling back to silent video`);
      exports.blood_free(pcmPtr, pcmByteLen);
      pcmPtr = 0;
    }
  }
}

const ptr = exports.blood_alloc(byteLen, 16) >>> 0;
if (ptr === 0) {
  if (pcmPtr !== 0) exports.blood_free(pcmPtr, pcmByteLen);
  throw new Error(`blood_alloc(${byteLen}, 16) returned 0`);
}

console.log(`Rendering ${totalFrames} frames (${width}x${height} @ ${fps} fps) -> ${outPath}`);

const ffmpegArgs = [
  '-y',
  '-f', 'rawvideo',
  '-pix_fmt', 'rgba',
  '-s', `${width}x${height}`,
  '-r', String(fps),
  '-i', 'pipe:0',
];

if (pcmPtr !== 0) {
  ffmpegArgs.push(
    '-f', 's16le',
    '-ar', String(sampleRate),
    '-ac', '1',
    '-i', audioPcmPath,
    '-c:v', 'libx264',
    '-preset', 'medium',
    '-crf', '18',
    '-pix_fmt', 'yuv420p',
    '-c:a', 'aac',
    '-b:a', '128k',
    '-shortest',
    '-movflags', '+faststart',
    outPath,
  );
} else {
  ffmpegArgs.push(
    '-c:v', 'libx264',
    '-preset', 'medium',
    '-crf', '18',
    '-pix_fmt', 'yuv420p',
    '-movflags', '+faststart',
    outPath,
  );
}

const ffmpeg = spawn('ffmpeg', ffmpegArgs, { stdio: ['pipe', 'inherit', 'pipe'] });

let stderrBuf = '';
ffmpeg.stderr.on('data', (chunk) => {
  stderrBuf += chunk.toString();
});

const exitPromise = once(ffmpeg, 'close');

try {
  for (let frame = 0; frame < totalFrames; frame++) {
    const rc = exports.render_frame(frame, totalFrames, ptr, byteLen);
    if (rc !== 0) {
      throw new Error(`render_frame(${frame}) returned ${rc}`);
    }
    const view = new Uint8Array(exports.memory.buffer, ptr, byteLen);
    if (!ffmpeg.stdin.write(view)) {
      await once(ffmpeg.stdin, 'drain');
    }
    if ((frame + 1) % 60 === 0 || frame === totalFrames - 1) {
      const elapsed = ((performance.now() - t0) / 1000).toFixed(2);
      console.log(`  frame ${frame + 1}/${totalFrames} (${elapsed}s)`);
    }
  }
  ffmpeg.stdin.end();
  const [code] = await exitPromise;
  if (code !== 0) {
    throw new Error(`ffmpeg exited with code ${code}\n${stderrBuf}`);
  }
} finally {
  exports.blood_free(ptr, byteLen);
  if (pcmPtr !== 0) {
    exports.blood_free(pcmPtr, pcmByteLen);
  }
}

const totalSec = ((performance.now() - t0) / 1000).toFixed(2);
const stat = fs.statSync(outPath);
console.log(`Done in ${totalSec}s. Output size: ${stat.size} bytes (${(stat.size / 1024).toFixed(1)} KiB)`);
