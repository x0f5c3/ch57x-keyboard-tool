import { cn } from "@/lib/utils";
import type { LayerConfig, SelectedElement, KnobBinding } from "@/types";
import { macroToDisplay } from "@/types";

interface KeyboardSvgProps {
    rows: number;
    columns: number;
    knobs: number;
    layer: LayerConfig | undefined;
    selectedElement: SelectedElement | null;
    onSelectElement: (el: SelectedElement) => void;
}

// ── Per-layout geometry definitions ──

interface KeyRect {
    x: number;
    y: number;
    w: number;
    h: number;
    row: number;
    col: number;
}

interface KnobCircle {
    cx: number;
    cy: number;
    r: number;
    index: number;
}

interface LayoutGeometry {
    viewBox: string;
    boardPath: string;
    keys: KeyRect[];
    knobCircles: KnobCircle[];
}

const KEY_W = 56;
const KEY_H = 56;
const KEY_GAP = 8;
const KEY_R = 8;
const KNOB_R = 30;

function makeKeys(
    rows: number,
    cols: number,
    startX: number,
    startY: number
): KeyRect[] {
    const keys: KeyRect[] = [];
    for (let r = 0; r < rows; r++) {
        for (let c = 0; c < cols; c++) {
            keys.push({
                x: startX + c * (KEY_W + KEY_GAP),
                y: startY + r * (KEY_H + KEY_GAP),
                w: KEY_W,
                h: KEY_H,
                row: r,
                col: c,
            });
        }
    }
    return keys;
}

function getLayout(
    rows: number,
    columns: number,
    knobs: number
): LayoutGeometry {
    // 3×4 + 2 knobs — large ergonomic pad
    if (rows === 3 && columns === 4 && knobs === 2) {
        const pad = 20;
        const keys = makeKeys(3, 4, pad, pad);
        const gridW = 4 * (KEY_W + KEY_GAP) - KEY_GAP;
        const gridH = 3 * (KEY_H + KEY_GAP) - KEY_GAP;
        const knobX = pad + gridW + 30 + KNOB_R;
        const totalW = knobX + KNOB_R + pad;
        const totalH = gridH + 2 * pad;
        return {
            viewBox: `0 0 ${totalW} ${totalH}`,
            boardPath: `M12,0 H${totalW - 12} Q${totalW},0 ${totalW},12 V${totalH - 12} Q${totalW},${totalH} ${totalW - 12},${totalH} H12 Q0,${totalH} 0,${totalH - 12} V12 Q0,0 12,0 Z`,
            keys,
            knobCircles: [
                { cx: knobX, cy: pad + KNOB_R + 4, r: KNOB_R, index: 0 },
                { cx: knobX, cy: totalH - pad - KNOB_R - 4, r: KNOB_R, index: 1 },
            ],
        };
    }

    // 3×3 + 2 knobs
    if (rows === 3 && columns === 3 && knobs === 2) {
        const pad = 20;
        const keys = makeKeys(3, 3, pad, pad);
        const gridW = 3 * (KEY_W + KEY_GAP) - KEY_GAP;
        const gridH = 3 * (KEY_H + KEY_GAP) - KEY_GAP;
        const knobX = pad + gridW + 30 + KNOB_R;
        const totalW = knobX + KNOB_R + pad;
        const totalH = gridH + 2 * pad;
        return {
            viewBox: `0 0 ${totalW} ${totalH}`,
            boardPath: `M12,0 H${totalW - 12} Q${totalW},0 ${totalW},12 V${totalH - 12} Q${totalW},${totalH} ${totalW - 12},${totalH} H12 Q0,${totalH} 0,${totalH - 12} V12 Q0,0 12,0 Z`,
            keys,
            knobCircles: [
                { cx: knobX, cy: pad + KNOB_R + 4, r: KNOB_R, index: 0 },
                { cx: knobX, cy: totalH - pad - KNOB_R - 4, r: KNOB_R, index: 1 },
            ],
        };
    }

    // 2×3 + 1 knob (rows=2, cols=3)
    if (rows === 2 && columns === 3 && knobs === 1) {
        const pad = 20;
        const keys = makeKeys(2, 3, pad, pad);
        const gridW = 3 * (KEY_W + KEY_GAP) - KEY_GAP;
        const gridH = 2 * (KEY_H + KEY_GAP) - KEY_GAP;
        const knobX = pad + gridW + 24 + KNOB_R;
        const totalW = knobX + KNOB_R + pad;
        const totalH = gridH + 2 * pad;
        return {
            viewBox: `0 0 ${totalW} ${totalH}`,
            boardPath: `M10,0 H${totalW - 10} Q${totalW},0 ${totalW},10 V${totalH - 10} Q${totalW},${totalH} ${totalW - 10},${totalH} H10 Q0,${totalH} 0,${totalH - 10} V10 Q0,0 10,0 Z`,
            keys,
            knobCircles: [
                { cx: knobX, cy: totalH / 2, r: KNOB_R, index: 0 },
            ],
        };
    }

    // 1×3 + 1 knob (slim bar)
    if (rows === 1 && columns === 3 && knobs === 1) {
        const pad = 16;
        const keys = makeKeys(1, 3, pad, pad);
        const gridW = 3 * (KEY_W + KEY_GAP) - KEY_GAP;
        const knobX = pad + gridW + 20 + KNOB_R;
        const totalW = knobX + KNOB_R + pad;
        const totalH = KEY_H + 2 * pad;
        return {
            viewBox: `0 0 ${totalW} ${totalH}`,
            boardPath: `M${totalH / 2},0 H${totalW - totalH / 2} A${totalH / 2},${totalH / 2} 0 0 1 ${totalW - totalH / 2},${totalH} H${totalH / 2} A${totalH / 2},${totalH / 2} 0 0 1 ${totalH / 2},0 Z`,
            keys,
            knobCircles: [
                { cx: knobX, cy: totalH / 2, r: KNOB_R - 4, index: 0 },
            ],
        };
    }

    // 1×4 no knobs (strip)
    if (rows === 1 && columns === 4 && knobs === 0) {
        const pad = 16;
        const keys = makeKeys(1, 4, pad, pad);
        const totalW = 4 * (KEY_W + KEY_GAP) - KEY_GAP + 2 * pad;
        const totalH = KEY_H + 2 * pad;
        return {
            viewBox: `0 0 ${totalW} ${totalH}`,
            boardPath: `M${totalH / 2},0 H${totalW - totalH / 2} A${totalH / 2},${totalH / 2} 0 0 1 ${totalW - totalH / 2},${totalH} H${totalH / 2} A${totalH / 2},${totalH / 2} 0 0 1 ${totalH / 2},0 Z`,
            keys,
            knobCircles: [],
        };
    }

    // Generic fallback
    const pad = 20;
    const keys = makeKeys(rows, columns, pad, pad);
    const gridW = columns * (KEY_W + KEY_GAP) - KEY_GAP;
    const gridH = rows * (KEY_H + KEY_GAP) - KEY_GAP;
    const knobX = knobs > 0 ? pad + gridW + 30 + KNOB_R : 0;
    const totalW = (knobs > 0 ? knobX + KNOB_R : pad + gridW) + pad;
    const totalH = gridH + 2 * pad;
    const knobCircles: KnobCircle[] = [];
    for (let i = 0; i < knobs; i++) {
        const cy = pad + (i * (gridH - 2 * KNOB_R)) / Math.max(1, knobs - 1) + KNOB_R;
        knobCircles.push({ cx: knobX, cy, r: KNOB_R, index: i });
    }
    return {
        viewBox: `0 0 ${totalW} ${totalH}`,
        boardPath: `M12,0 H${totalW - 12} Q${totalW},0 ${totalW},12 V${totalH - 12} Q${totalW},${totalH} ${totalW - 12},${totalH} H12 Q0,${totalH} 0,${totalH - 12} V12 Q0,0 12,0 Z`,
        keys,
        knobCircles,
    };
}

// ── SVG Knob component ──

function SvgKnob({
    circle,
    knobData,
    selectedElement,
    onSelectElement,
}: {
    circle: KnobCircle;
    knobData: KnobBinding | undefined;
    selectedElement: SelectedElement | null;
    onSelectElement: (el: SelectedElement) => void;
}) {
    const { cx, cy, r, index } = circle;

    const isSelected = (action: "ccw" | "press" | "cw") =>
        selectedElement?.type === "knob" &&
        selectedElement.index === index &&
        selectedElement.action === action;

    // Knob body
    const outerR = r;
    const innerR = r * 0.52;

    // Arc segments: left half = CCW, right half = CW, center = Press
    return (
        <g>
            {/* Knob body shadow */}
            <circle cx={cx} cy={cy} r={outerR + 2} fill="black" opacity={0.2} />

            {/* Outer ring — CCW zone (left arc) */}
            <path
                d={`M${cx},${cy - outerR} A${outerR},${outerR} 0 0 0 ${cx},${cy + outerR} L${cx},${cy + innerR} A${innerR},${innerR} 0 0 1 ${cx},${cy - innerR} Z`}
                className={cn(
                    "cursor-pointer transition-colors duration-150",
                    isSelected("ccw")
                        ? "fill-primary/40 stroke-primary"
                        : knobData?.ccw
                            ? "fill-primary/15 stroke-primary/40 hover:fill-primary/25"
                            : "fill-muted/60 stroke-border hover:fill-muted"
                )}
                strokeWidth={1.5}
                onClick={() => onSelectElement({ type: "knob", index, action: "ccw" })}
            />

            {/* Outer ring — CW zone (right arc) */}
            <path
                d={`M${cx},${cy - outerR} A${outerR},${outerR} 0 0 1 ${cx},${cy + outerR} L${cx},${cy + innerR} A${innerR},${innerR} 0 0 0 ${cx},${cy - innerR} Z`}
                className={cn(
                    "cursor-pointer transition-colors duration-150",
                    isSelected("cw")
                        ? "fill-primary/40 stroke-primary"
                        : knobData?.cw
                            ? "fill-primary/15 stroke-primary/40 hover:fill-primary/25"
                            : "fill-muted/60 stroke-border hover:fill-muted"
                )}
                strokeWidth={1.5}
                onClick={() => onSelectElement({ type: "knob", index, action: "cw" })}
            />

            {/* Center press button */}
            <circle
                cx={cx}
                cy={cy}
                r={innerR - 2}
                className={cn(
                    "cursor-pointer transition-colors duration-150",
                    isSelected("press")
                        ? "fill-primary/40 stroke-primary"
                        : knobData?.press
                            ? "fill-primary/15 stroke-primary/40 hover:fill-primary/25"
                            : "fill-muted/80 stroke-border hover:fill-accent"
                )}
                strokeWidth={1.5}
                onClick={() => onSelectElement({ type: "knob", index, action: "press" })}
            />

            {/* Labels */}
            <text
                x={cx - outerR * 0.72}
                y={cy + 3}
                textAnchor="middle"
                className="fill-muted-foreground text-[8px] pointer-events-none select-none"
            >
                {knobData?.ccw ? macroToDisplay(knobData.ccw) : "↺"}
            </text>
            <text
                x={cx + outerR * 0.72}
                y={cy + 3}
                textAnchor="middle"
                className="fill-muted-foreground text-[8px] pointer-events-none select-none"
            >
                {knobData?.cw ? macroToDisplay(knobData.cw) : "↻"}
            </text>
            <text
                x={cx}
                y={cy + 3}
                textAnchor="middle"
                className="fill-foreground text-[8px] pointer-events-none select-none font-medium"
            >
                {knobData?.press ? macroToDisplay(knobData.press) : "⏎"}
            </text>

            {/* Knob indicator notch */}
            <line
                x1={cx}
                y1={cy - outerR + 4}
                x2={cx}
                y2={cy - outerR + 10}
                stroke="currentColor"
                className="text-muted-foreground"
                strokeWidth={2}
                strokeLinecap="round"
            />
        </g>
    );
}

// ── Main SVG keyboard ──

export function KeyboardSvg({
    rows,
    columns,
    knobs,
    layer,
    selectedElement,
    onSelectElement,
}: KeyboardSvgProps) {
    const geo = getLayout(rows, columns, knobs);

    return (
        <div className="flex justify-center py-4">
            <svg
                viewBox={geo.viewBox}
                className="w-full max-w-[560px] drop-shadow-lg"
                style={{ filter: "drop-shadow(0 4px 16px rgba(0,0,0,0.3))" }}
            >
                {/* Defs */}
                <defs>
                    <linearGradient id="board-grad" x1="0%" y1="0%" x2="0%" y2="100%">
                        <stop offset="0%" stopColor="hsl(var(--card))" stopOpacity={1} />
                        <stop offset="100%" stopColor="hsl(var(--card))" stopOpacity={0.85} />
                    </linearGradient>
                    <linearGradient id="keycap-grad" x1="0%" y1="0%" x2="0%" y2="100%">
                        <stop offset="0%" stopColor="hsl(var(--muted))" stopOpacity={0.9} />
                        <stop offset="100%" stopColor="hsl(var(--muted))" stopOpacity={0.5} />
                    </linearGradient>
                    <filter id="key-shadow">
                        <feDropShadow dx="0" dy="1" stdDeviation="1.5" floodOpacity="0.3" />
                    </filter>
                </defs>

                {/* Board */}
                <path
                    d={geo.boardPath}
                    className="fill-card stroke-border"
                    strokeWidth={1.5}
                />

                {/* RGB glow strip (for slim layouts) */}
                {rows === 1 && (
                    <rect
                        x={8}
                        y={(parseInt(geo.viewBox.split(" ")[3]) || 88) - 10}
                        width={(parseInt(geo.viewBox.split(" ")[2]) || 300) - 16}
                        height={4}
                        rx={2}
                        className="fill-primary/20"
                    />
                )}

                {/* Keys */}
                {geo.keys.map((k) => {
                    const idx = k.row * columns + k.col;
                    const binding = layer?.buttons[k.row]?.[k.col];
                    const isSelected =
                        selectedElement?.type === "button" &&
                        selectedElement.row === k.row &&
                        selectedElement.col === k.col;

                    return (
                        <g
                            key={idx}
                            className="cursor-pointer"
                            onClick={() =>
                                onSelectElement({ type: "button", row: k.row, col: k.col })
                            }
                        >
                            {/* Keycap */}
                            <rect
                                x={k.x}
                                y={k.y}
                                width={k.w}
                                height={k.h}
                                rx={KEY_R}
                                filter="url(#key-shadow)"
                                className={cn(
                                    "transition-colors duration-150",
                                    isSelected
                                        ? "fill-primary/30 stroke-primary"
                                        : binding
                                            ? "fill-primary/10 stroke-primary/50"
                                            : "fill-muted/60 stroke-border hover:fill-muted"
                                )}
                                strokeWidth={isSelected ? 2 : 1.5}
                            />
                            {/* Keycap top highlight */}
                            <rect
                                x={k.x + 4}
                                y={k.y + 3}
                                width={k.w - 8}
                                height={k.h - 10}
                                rx={KEY_R - 2}
                                className={cn(
                                    "pointer-events-none transition-colors duration-150",
                                    isSelected
                                        ? "fill-primary/15"
                                        : binding
                                            ? "fill-primary/5"
                                            : "fill-foreground/[0.03]"
                                )}
                            />
                            {/* Key label */}
                            <text
                                x={k.x + k.w / 2}
                                y={k.y + 14}
                                textAnchor="middle"
                                className="fill-muted-foreground text-[9px] font-mono pointer-events-none select-none"
                            >
                                K{idx + 1}
                            </text>
                            {/* Binding */}
                            {binding && (
                                <text
                                    x={k.x + k.w / 2}
                                    y={k.y + k.h / 2 + 6}
                                    textAnchor="middle"
                                    className="fill-foreground text-[10px] font-medium pointer-events-none select-none"
                                >
                                    {(() => { const d = macroToDisplay(binding); return d.length > 7 ? d.slice(0, 6) + "…" : d; })()}
                                </text>
                            )}
                        </g>
                    );
                })}

                {/* Knobs */}
                {geo.knobCircles.map((circle) => (
                    <SvgKnob
                        key={circle.index}
                        circle={circle}
                        knobData={layer?.knobs[circle.index]}
                        selectedElement={selectedElement}
                        onSelectElement={onSelectElement}
                    />
                ))}
            </svg>
        </div>
    );
}
