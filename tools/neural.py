"""Runs super-resolution / material-map networks on small tiling images."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import torch
from spandrel import ImageModelDescriptor, ModelLoader

DEVICE = torch.device(
    "mps" if torch.backends.mps.is_available() else "cuda" if torch.cuda.is_available() else "cpu"
)


class Net:
    def __init__(self, path: str | Path) -> None:
        model = ModelLoader().load_from_file(str(path))
        if not isinstance(model, ImageModelDescriptor):
            raise TypeError(f"{path} is not a single-image model")
        self.model = model.to(DEVICE).eval()
        self.scale = model.scale

    def __call__(self, rgb: np.ndarray, pad: int = 16, wrap: bool = True) -> np.ndarray:
        """rgb: float32 [h, w, 3] in 0..1. Wrap-pads so tiling textures stay seamless."""
        h, w, _ = rgb.shape
        # Round the padded size up to a multiple of 16: windowed transformers need it.
        ph, pw = (-(h + 2 * pad)) % 16, (-(w + 2 * pad)) % 16
        mode = "wrap" if wrap else "edge"
        padded = np.pad(rgb, ((pad, pad + ph), (pad, pad + pw), (0, 0)), mode=mode)
        tensor = torch.from_numpy(padded.transpose(2, 0, 1).copy())[None].float().to(DEVICE)
        with torch.inference_mode():
            out = self.model(tensor)[0].float().clamp(0, 1).cpu().numpy().transpose(1, 2, 0)
        s = self.scale
        return out[pad * s : (pad + h) * s, pad * s : (pad + w) * s]
