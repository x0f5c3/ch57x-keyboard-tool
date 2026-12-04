import { useState } from "react";
import "./App.css";

import { useKeyboard } from "@/hooks/useKeyboard";
import { KeyboardVisual } from "@/components/KeyboardVisual";
import { KeyBindingDialog } from "@/components/KeyBindingDialog";
import { LayerTabs } from "@/components/LayerTabs";

import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Separator } from "@/components/ui/separator";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  CheckCircle2,
  Upload,
  Keyboard as KeyboardIcon,
  RotateCcw,
  Usb,
} from "lucide-react";

function App() {
  const kb = useKeyboard();
  const [dialogOpen, setDialogOpen] = useState(false);

  const handleElementClick = (el: Parameters<typeof kb.setSelectedElement>[0]) => {
    kb.setSelectedElement(el);
    setDialogOpen(true);
  };

  return (
    <div className="min-h-screen bg-background text-foreground">
      {/* ── Top bar ── */}
      <header className="sticky top-0 z-50 border-b border-border/50 bg-background/80 backdrop-blur-md">
        <div className="mx-auto flex max-w-5xl items-center gap-4 px-6 py-3">
          <div className="flex items-center gap-2">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary">
              <KeyboardIcon className="h-4 w-4 text-primary-foreground" />
            </div>
            <div>
              <h1 className="text-sm font-semibold leading-tight">
                CH57x Configurator
              </h1>
              <p className="text-[10px] text-muted-foreground leading-tight">
                Macro keyboard tool
              </p>
            </div>
          </div>

          <Separator orientation="vertical" className="h-8" />

          {/* Layout selector */}
          <Select
            value={String(kb.selectedLayoutIdx)}
            onValueChange={(v) => kb.selectLayout(Number(v))}
          >
            <SelectTrigger className="w-[240px] h-8 text-xs">
              <SelectValue placeholder="Select layout" />
            </SelectTrigger>
            <SelectContent>
              {kb.layouts.map((l, i) => (
                <SelectItem key={l.name} value={String(i)} className="text-xs">
                  {l.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>

          {/* Orientation */}
          <Select
            value={kb.orientation}
            onValueChange={(v) => kb.setOrientation(v as typeof kb.orientation)}
          >
            <SelectTrigger className="w-[160px] h-8 text-xs">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="normal" className="text-xs">Normal</SelectItem>
              <SelectItem value="upsidedown" className="text-xs">Upside Down</SelectItem>
              <SelectItem value="clockwise" className="text-xs">Clockwise</SelectItem>
              <SelectItem value="counterclockwise" className="text-xs">Counter-Clockwise</SelectItem>
            </SelectContent>
          </Select>

          <div className="ml-auto flex gap-2">
            <Button
              variant="outline"
              size="sm"
              onClick={kb.detectDevices}
              className="gap-1.5 text-xs"
            >
              <Usb className="h-3.5 w-3.5" />
              Detect
            </Button>
            <Button
              variant="outline"
              size="sm"
              onClick={kb.validate}
              className="gap-1.5 text-xs"
            >
              <CheckCircle2 className="h-3.5 w-3.5" />
              Validate
            </Button>
            <Button
              size="sm"
              onClick={kb.upload}
              className="gap-1.5 text-xs"
            >
              <Upload className="h-3.5 w-3.5" />
              Upload
            </Button>
          </div>
        </div>
      </header>

      {/* ── Main content ── */}
      <main className="mx-auto max-w-5xl px-6 py-6 space-y-4">
        {/* Layout info */}
        {kb.layout && (
          <div className="flex items-center gap-3">
            <Badge variant="secondary" className="text-xs font-mono">
              {kb.layout.rows}×{kb.layout.columns}
            </Badge>
            {kb.layout.knobs > 0 && (
              <Badge variant="secondary" className="text-xs font-mono flex items-center gap-1">
                <RotateCcw className="h-3 w-3" />
                {kb.layout.knobs} knob{kb.layout.knobs > 1 ? "s" : ""}
              </Badge>
            )}
            <span className="text-xs text-muted-foreground">
              {kb.layout.description}
            </span>
            <span className="ml-auto text-xs text-muted-foreground">
              {kb.layers.length} layer{kb.layers.length > 1 ? "s" : ""}
            </span>
            {kb.detectedDevices.length > 0 && (
              <Badge variant="outline" className="text-[10px] font-mono flex items-center gap-1 border-green-500/40 text-green-400">
                <Usb className="h-3 w-3" />
                0x{kb.detectedDevices[0].product_id.toString(16).toUpperCase()}
                <span className="text-muted-foreground">
                  {kb.detectedDevices[0].bus}:{kb.detectedDevices[0].address}
                </span>
              </Badge>
            )}
          </div>
        )}

        {/* Layer tabs */}
        <LayerTabs
          layers={kb.layers}
          currentLayerIdx={kb.currentLayerIdx}
          onSelectLayer={kb.setCurrentLayerIdx}
          onAddLayer={kb.addLayer}
          onRemoveLayer={kb.removeLayer}
        />

        {/* Keyboard visual */}
        {kb.layout && (
          <KeyboardVisual
            rows={kb.layout.rows}
            columns={kb.layout.columns}
            knobs={kb.layout.knobs}
            layer={kb.currentLayer}
            selectedElement={kb.selectedElement}
            onSelectElement={handleElementClick}
          />
        )}

        {/* Status */}
        {kb.status && (
          <div
            className={`rounded-lg border px-4 py-2.5 text-xs ${kb.status.includes("✓")
              ? "border-green-500/30 bg-green-500/5 text-green-400"
              : kb.status.includes("failed") || kb.status.includes("Failed")
                ? "border-destructive/30 bg-destructive/5 text-destructive"
                : "border-border bg-muted/30 text-muted-foreground"
              }`}
          >
            {kb.status}
          </div>
        )}
      </main>

      {/* ── Key Binding Dialog ── */}
      <KeyBindingDialog
        open={dialogOpen}
        onOpenChange={setDialogOpen}
        selectedElement={kb.selectedElement}
        currentBinding={kb.currentBinding}
        availableKeys={kb.availableKeys}
        onSave={kb.setBinding}
        onClear={kb.clearBinding}
      />
    </div>
  );
}

export default App;
