"""Design a warm female AI-assistant voice (Qwen3-TTS VoiceDesign), then clone it
(Qwen3-TTS Base) for each narration line, so every line has the same voice."""
import sys, json
from pathlib import Path
import numpy as np, soundfile as sf, torch
from qwen_tts import Qwen3TTSModel

out = Path(sys.argv[1])
M = Path.home() / ".rotorfisico/modelos"
dev = "mps" if torch.backends.mps.is_available() else "cpu"
dt = torch.bfloat16 if dev == "mps" else torch.float32

INSTRUCCION = ("Woman in her early thirties, native Mexican Spanish speaker with a neutral accent. "
    "Warm, calm, clear mid-pitched voice with a gentle smile in it, like a polished, friendly AI "
    "assistant guiding the listener through an analysis. Confident and articulate, smooth delivery, "
    "measured pace, soft but present, never excited, never shouting, natural rhythm.")
REFERENCIA = ("Hola. Soy tu asistente de análisis. Hoy vamos a ver qué le pide la sentadilla a cada "
    "articulación, con números calculados y explicados paso a paso.")
torch.manual_seed(11)
dis = Qwen3TTSModel.from_pretrained(str(M / "Qwen3-TTS-12Hz-1.7B-VoiceDesign"), device_map=dev, dtype=dt)
wavs, sr = dis.generate_voice_design(text=REFERENCIA, language="Spanish", instruct=INSTRUCCION)
sf.write(out / "referencia.wav", wavs[0], sr)
(out / "referencia.txt").write_text(REFERENCIA, encoding="utf-8")
del dis
lineas = json.loads((out / "lineas.json").read_text(encoding="utf-8"))
base = Qwen3TTSModel.from_pretrained(str(M / "Qwen3-TTS-12Hz-0.6B-Base"), device_map=dev, dtype=dt)
prompt = base.create_voice_clone_prompt(ref_audio=str(out / "referencia.wav"), ref_text=REFERENCIA)
for i, l in enumerate(lineas):
    torch.manual_seed(7)
    w, sr2 = base.generate_voice_clone(text=l, language="Spanish", voice_clone_prompt=prompt)
    sf.write(out / f"l{i}.wav", w[0], sr2)
    print(i, round(len(w[0]) / sr2, 2), l, flush=True)
