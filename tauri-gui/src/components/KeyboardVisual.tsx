import { KeyboardSvg } from "@/components/KeyboardSvg";
import type { LayerConfig, SelectedElement } from "@/types";

interface KeyboardVisualProps {
    rows: number;
    columns: number;
    knobs: number;
    layer: LayerConfig | undefined;
    selectedElement: SelectedElement | null;
    onSelectElement: (el: SelectedElement) => void;
}

export function KeyboardVisual(props: KeyboardVisualProps) {
    return <KeyboardSvg {...props} />;
}
