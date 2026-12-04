import { useCallback, useEffect, useMemo, useState } from "react";
import type {
  AvailableKeys,
  ConfigData,
  DetectedDevice,
  KeyboardLayoutInfo,
  KnobData,
  LayerConfig,
  LayerData,
  MacroData,
  Orientation,
  SelectedElement,
} from "@/types";
import { commands } from "@/bindings";

function emptyLayer(rows: number, cols: number, knobCount: number): LayerConfig {
  return {
    buttons: Array.from({ length: rows }, () =>
      Array.from({ length: cols }, () => null)
    ),
    knobs: Array.from({ length: knobCount }, () => ({
      ccw: null,
      press: null,
      cw: null,
    })),
  };
}
/** Convert UI state → ConfigData for the Rust backend. */
function toConfigData(
  layers: LayerConfig[],
  orientation: Orientation,
  rows: number,
  columns: number,
  knobCount: number
): ConfigData {
  // For vertical orientations, Rust expects dimensions swapped in the buttons array.
  const isVertical = orientation === "clockwise" || orientation === "counterclockwise";
  const displayRows = isVertical ? columns : rows;
  const displayCols = isVertical ? rows : columns;

  const payloadLayers: LayerData[] = layers.map((layer) => {
    const buttons: (MacroData | null)[][] = [];
    for (let r = 0; r < displayRows; r++) {
      const row: (MacroData | null)[] = [];
      for (let c = 0; c < displayCols; c++) {
        const sr = isVertical ? c : r;
        const sc = isVertical ? r : c;
        row.push(layer.buttons[sr]?.[sc] ?? null);
      }
      buttons.push(row);
    }
    const knobs: KnobData[] = layer.knobs.map((k) => ({
      ccw: k.ccw,
      press: k.press,
      cw: k.cw,
    }));
    return { buttons, knobs };
  });

  return {
    orientation,
    rows,
    columns,
    knobs: knobCount,
    layers: payloadLayers,
  };
}

export function useKeyboard() {
  const [layouts, setLayouts] = useState<KeyboardLayoutInfo[]>([]);
  const [selectedLayoutIdx, setSelectedLayoutIdx] = useState(0);
  const [orientation, setOrientation] = useState<Orientation>("normal");
  const [layers, setLayers] = useState<LayerConfig[]>([]);
  const [currentLayerIdx, setCurrentLayerIdx] = useState(0);
  const [selectedElement, setSelectedElement] = useState<SelectedElement | null>(null);
  const [availableKeys, setAvailableKeys] = useState<AvailableKeys>({
    keys: [],
    modifiers: [],
    media: [],
    mouse_buttons: [],
    mouse_modifiers: [],
  });
  const [status, setStatus] = useState("");
  const [detectedDevices, setDetectedDevices] = useState<DetectedDevice[]>([]);

  const layout = useMemo(() => layouts[selectedLayoutIdx], [layouts, selectedLayoutIdx]);
  const currentLayer = useMemo(() => layers[currentLayerIdx], [layers, currentLayerIdx]);

  // Bootstrap
  useEffect(() => {
    async function init() {
      const [supported, keys] = await Promise.all([
        commands.cmdSupportedLayouts(),
        commands.cmdAvailableKeys(),
      ]);
      setLayouts(supported);
      setAvailableKeys(keys);
      if (supported.length > 0) {
        const l = supported[0];
        setLayers([emptyLayer(l.rows, l.columns, l.knobs)]);
      }
    }
    init().catch((e) => setStatus(`Failed to load: ${e}`));
  }, []);

  // When layout changes, reset layers
  const selectLayout = useCallback(
    (idx: number) => {
      const l = layouts[idx];
      if (!l) return;
      setSelectedLayoutIdx(idx);
      setLayers([emptyLayer(l.rows, l.columns, l.knobs)]);
      setCurrentLayerIdx(0);
      setSelectedElement(null);
    },
    [layouts]
  );

  const addLayer = useCallback(() => {
    if (!layout) return;
    setLayers((prev) => [...prev, emptyLayer(layout.rows, layout.columns, layout.knobs)]);
    setCurrentLayerIdx(layers.length);
  }, [layout, layers.length]);

  const removeLayer = useCallback(
    (idx: number) => {
      if (layers.length <= 1) return;
      setLayers((prev) => prev.filter((_, i) => i !== idx));
      setCurrentLayerIdx((prev) => Math.min(prev, layers.length - 2));
    },
    [layers.length]
  );

  const setBinding = useCallback(
    (macro: MacroData) => {
      if (!selectedElement) return;
      setLayers((prev) => {
        const next = prev.map((l) => ({
          buttons: l.buttons.map((r) => [...r]),
          knobs: l.knobs.map((k) => ({ ...k })),
        }));
        const layer = next[currentLayerIdx];
        if (selectedElement.type === "button") {
          layer.buttons[selectedElement.row][selectedElement.col] = macro;
        } else {
          layer.knobs[selectedElement.index][selectedElement.action] = macro;
        }
        return next;
      });
    },
    [selectedElement, currentLayerIdx]
  );

  const clearBinding = useCallback(() => {
    if (!selectedElement) return;
    setLayers((prev) => {
      const next = prev.map((l) => ({
        buttons: l.buttons.map((r) => [...r]),
        knobs: l.knobs.map((k) => ({ ...k })),
      }));
      const layer = next[currentLayerIdx];
      if (selectedElement.type === "button") {
        layer.buttons[selectedElement.row][selectedElement.col] = null;
      } else {
        layer.knobs[selectedElement.index][selectedElement.action] = null;
      }
      return next;
    });
  }, [selectedElement, currentLayerIdx]);

  // Current binding for the selected element
  const currentBinding = useMemo((): MacroData | null => {
    if (!selectedElement || !currentLayer) return null;
    if (selectedElement.type === "button") {
      return currentLayer.buttons[selectedElement.row]?.[selectedElement.col] ?? null;
    }
    return currentLayer.knobs[selectedElement.index]?.[selectedElement.action] ?? null;
  }, [selectedElement, currentLayer]);

  // Build structured config payload for Rust
  const configData = useMemo((): ConfigData | null => {
    if (!layout) return null;
    return toConfigData(layers, orientation, layout.rows, layout.columns, layout.knobs);
  }, [layers, orientation, layout]);

  const validate = useCallback(async () => {
    if (!configData) return;
    try {
      const result = await commands.cmdValidateConfig(configData);
      if (result.status === "error") throw result.error;
      const summary = result.data;
      setStatus(`Valid ✓ — ${summary.layers} layers, ${summary.buttons} buttons, ${summary.knobs} knobs`);
    } catch (e) {
      setStatus(`Validation failed: ${e}`);
    }
  }, [configData]);

  const upload = useCallback(async () => {
    if (!configData) return;
    try {
      setStatus("Uploading…");
      const result = await commands.cmdUploadConfig(configData);
      if (result.status === "error") throw result.error;
      setStatus("Upload successful ✓");
    } catch (e) {
      setStatus(`Upload failed: ${e}`);
    }
  }, [configData]);

  const detectDevices = useCallback(async () => {
    try {
      setStatus("Scanning USB…");
      const devices = await commands.cmdDetectDevices();
      setDetectedDevices(devices);
      if (devices.length === 0) {
        setStatus("No CH57x device found");
        return;
      }
      const dev = devices[0];
      const pid = dev.product_id.toString(16).toUpperCase();
      // Match layout by dimensions reported by the device
      const idx = layouts.findIndex(
        (l) => l.rows === dev.rows && l.columns === dev.columns && l.knobs === dev.knobs,
      );
      if (idx >= 0) {
        selectLayout(idx);
        setStatus(`Detected device 0x${pid} at ${dev.bus}:${dev.address} ✓`);
      } else {
        setStatus(`Detected device 0x${pid} — please select layout manually`);
      }
    } catch (e) {
      setStatus(`Detection failed: ${e}`);
    }
  }, [layouts, selectLayout]);

  return {
    layouts,
    layout,
    selectedLayoutIdx,
    selectLayout,
    orientation,
    setOrientation,
    layers,
    currentLayerIdx,
    setCurrentLayerIdx,
    addLayer,
    removeLayer,
    currentLayer,
    selectedElement,
    setSelectedElement,
    availableKeys,
    setBinding,
    clearBinding,
    currentBinding,
    status,
    setStatus,
    validate,
    upload,
    detectedDevices,
    detectDevices,
  };
}
