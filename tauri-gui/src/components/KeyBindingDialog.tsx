import { useEffect, useMemo, useState } from "react";
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Label } from "@/components/ui/label";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Separator } from "@/components/ui/separator";
import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from "@/components/ui/popover";
import {
    Command,
    CommandEmpty,
    CommandGroup,
    CommandInput,
    CommandItem,
    CommandList,
} from "@/components/ui/command";
import { Check, ChevronDown, Keyboard, Mouse, Music, Plus, Trash2, X } from "lucide-react";
import { cn } from "@/lib/utils";
import { macroToDisplay } from "@/types";
import type {
    AccordData,
    AvailableKeys,
    MacroData,
    MouseActionData,
    MouseEventData,
    SelectedElement,
} from "@/types";

interface KeyBindingDialogProps {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    selectedElement: SelectedElement | null;
    currentBinding: MacroData | null;
    availableKeys: AvailableKeys;
    onSave: (macro: MacroData) => void;
    onClear: () => void;
}

type MacroTab = "keyboard" | "media" | "mouse";
type MouseActionType = "click" | "wheel" | "move" | "drag";

// ── Mouse action state ────────────────────────────────────────────────────────

interface ClickState { buttons: string[] }
interface WheelState { amount: number }
interface MoveState { dx: number; dy: number }
interface DragState { buttons: string[]; dx: number; dy: number }

function buildMouseActionData(
    actionType: MouseActionType,
    click: ClickState,
    wheel: WheelState,
    move: MoveState,
    drag: DragState,
): MouseActionData {
    switch (actionType) {
        case "click": return { type: "click", buttons: click.buttons };
        case "wheel": return { type: "wheel", amount: wheel.amount };
        case "move":  return { type: "move", dx: move.dx, dy: move.dy };
        case "drag":  return { type: "drag", buttons: drag.buttons, dx: drag.dx, dy: drag.dy };
    }
}

function extractMouseState(event: MouseEventData) {
    const a = event.action;
    return {
        modifier: event.modifier ?? "",
        actionType: a.type as MouseActionType,
        click: a.type === "click" ? { buttons: a.buttons } : { buttons: ["left"] },
        wheel: a.type === "wheel" ? { amount: a.amount } : { amount: 1 },
        move:  a.type === "move"  ? { dx: a.dx, dy: a.dy } : { dx: 5, dy: 0 },
        drag:  a.type === "drag"  ? { buttons: a.buttons, dx: a.dx, dy: a.dy } : { buttons: ["left"], dx: 0, dy: 5 },
    };
}

// ── Component ─────────────────────────────────────────────────────────────────

export function KeyBindingDialog({
    open,
    onOpenChange,
    selectedElement,
    currentBinding,
    availableKeys,
    onSave,
    onClear,
}: KeyBindingDialogProps) {
    // ── Keyboard tab state ──
    const [macroTab, setMacroTab] = useState<MacroTab>("keyboard");
    const [chords, setChords] = useState<AccordData[]>([{ modifiers: [], key: null }]);

    // ── Media tab state ──
    const [mediaCode, setMediaCode] = useState("");

    // ── Mouse tab state ──
    const [mouseModifier, setMouseModifier] = useState("");
    const [mouseActionType, setMouseActionType] = useState<MouseActionType>("click");
    const [clickState, setClickState] = useState<ClickState>({ buttons: ["left"] });
    const [wheelState, setWheelState] = useState<WheelState>({ amount: 1 });
    const [moveState, setMoveState] = useState<MoveState>({ dx: 5, dy: 0 });
    const [dragState, setDragState] = useState<DragState>({ buttons: ["left"], dx: 0, dy: 5 });

    // ── Populate state from currentBinding when dialog opens ──
    useEffect(
        () => {
            if (open) {
                if (currentBinding) {
                    switch (currentBinding.type) {
                        case "keyboard":
                            setMacroTab("keyboard");
                            setChords(
                                currentBinding.chords.length > 0
                                    ? currentBinding.chords
                                    : [{ modifiers: [], key: null }]
                            );
                            break;
                        case "media":
                            setMacroTab("media");
                            setMediaCode(currentBinding.code);
                            break;
                        case "mouse": {
                            setMacroTab("mouse");
                            const s = extractMouseState(currentBinding.event);
                            setMouseModifier(s.modifier);
                            setMouseActionType(s.actionType);
                            setClickState(s.click);
                            setWheelState(s.wheel);
                            setMoveState(s.move);
                            setDragState(s.drag);
                            break;
                        }
                    }
                } else {
                    setMacroTab("keyboard");
                    setChords([{ modifiers: [], key: null }]);
                    setMediaCode("");
                    setMouseModifier("");
                    setMouseActionType("click");
                    setClickState({ buttons: ["left"] });
                    setWheelState({ amount: 1 });
                    setMoveState({ dx: 5, dy: 0 });
                    setDragState({ buttons: ["left"], dx: 0, dy: 5 });
                }
            }
        },
        [open, currentBinding]
    );

    // ── Keyboard chord helpers ──
    const toggleModifier = (chordIdx: number, mod: string) => {
        setChords((prev) =>
            prev.map((c, i) => {
                if (i !== chordIdx) return c;
                const mods = c.modifiers.includes(mod)
                    ? c.modifiers.filter((m) => m !== mod)
                    : [...c.modifiers, mod];
                return { ...c, modifiers: mods };
            })
        );
    };

    const setChordKey = (chordIdx: number, key: string | null) => {
        setChords((prev) =>
            prev.map((c, i) => (i === chordIdx ? { ...c, key } : c))
        );
    };

    const addChord = () =>
        setChords((prev) => [...prev, { modifiers: [], key: null }]);

    const removeChord = (idx: number) =>
        setChords((prev) => prev.filter((_, i) => i !== idx));

    // ── Mouse button toggle ──
    const toggleMouseButton = (
        buttons: string[],
        btn: string,
        set: (b: string[]) => void
    ) => {
        set(
            buttons.includes(btn)
                ? buttons.filter((b) => b !== btn)
                : [...buttons, btn]
        );
    };

    // ── Build MacroData from current UI state ──
    const macro = useMemo((): MacroData | null => {
        switch (macroTab) {
            case "keyboard": {
                const validChords = chords.filter(
                    (c) => c.key !== null || c.modifiers.length > 0
                );
                if (validChords.length === 0) return null;
                return { type: "keyboard", chords: validChords };
            }
            case "media":
                return mediaCode ? { type: "media", code: mediaCode } : null;
            case "mouse": {
                const action = buildMouseActionData(
                    mouseActionType,
                    clickState,
                    wheelState,
                    moveState,
                    dragState
                );
                const event: MouseEventData = {
                    modifier: mouseModifier || null,
                    action,
                };
                return { type: "mouse", event };
            }
        }
    }, [macroTab, chords, mediaCode, mouseModifier, mouseActionType, clickState, wheelState, moveState, dragState]);

    const elementLabel = useMemo(() => {
        if (!selectedElement) return "";
        if (selectedElement.type === "button") {
            return `Button K${selectedElement.row * 100 + selectedElement.col + 1}`;
        }
        const actionLabels = { ccw: "Counter-Clockwise", press: "Press", cw: "Clockwise" };
        return `Knob ${selectedElement.index + 1} — ${actionLabels[selectedElement.action]}`;
    }, [selectedElement]);

    const handleSave = () => {
        if (!macro) return;
        onSave(macro);
        onOpenChange(false);
    };

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogContent className="sm:max-w-[520px] max-h-[90vh] flex flex-col">
                <DialogHeader>
                    <DialogTitle>Configure Binding</DialogTitle>
                    <DialogDescription>{elementLabel}</DialogDescription>
                </DialogHeader>

                <Tabs
                    value={macroTab}
                    onValueChange={(v) => setMacroTab(v as MacroTab)}
                    className="flex-1 min-h-0"
                >
                    <TabsList className="w-full">
                        <TabsTrigger value="keyboard" className="flex-1 gap-1.5">
                            <Keyboard className="h-3.5 w-3.5" />
                            Keyboard
                        </TabsTrigger>
                        <TabsTrigger value="media" className="flex-1 gap-1.5">
                            <Music className="h-3.5 w-3.5" />
                            Media
                        </TabsTrigger>
                        <TabsTrigger value="mouse" className="flex-1 gap-1.5">
                            <Mouse className="h-3.5 w-3.5" />
                            Mouse
                        </TabsTrigger>
                    </TabsList>

                    {/* ── Keyboard Tab ── */}
                    <TabsContent value="keyboard" className="mt-4 space-y-4">
                        <ScrollArea className="max-h-[340px] pr-2">
                            <div className="space-y-4">
                                {chords.map((chord, ci) => (
                                    <div key={ci} className="space-y-3">
                                        {ci > 0 && (
                                            <div className="flex items-center gap-2">
                                                <Separator className="flex-1" />
                                                <span className="text-[10px] text-muted-foreground">
                                                    then
                                                </span>
                                                <Separator className="flex-1" />
                                                <button
                                                    onClick={() => removeChord(ci)}
                                                    className="text-muted-foreground hover:text-destructive transition-colors"
                                                >
                                                    <X className="h-3.5 w-3.5" />
                                                </button>
                                            </div>
                                        )}
                                        {/* Modifiers */}
                                        <div>
                                            <Label className="text-xs mb-1.5 block text-muted-foreground">
                                                Modifiers
                                            </Label>
                                            <div className="flex flex-wrap gap-1.5">
                                                {availableKeys.modifiers.map((mod) => (
                                                    <button
                                                        key={mod}
                                                        onClick={() => toggleModifier(ci, mod)}
                                                        className={cn(
                                                            "px-2 py-1 rounded-md text-xs font-medium border transition-all",
                                                            chord.modifiers.includes(mod)
                                                                ? "bg-primary text-primary-foreground border-primary"
                                                                : "bg-muted/50 text-muted-foreground border-border hover:border-primary/40"
                                                        )}
                                                    >
                                                        {mod}
                                                    </button>
                                                ))}
                                            </div>
                                        </div>
                                        {/* Key picker */}
                                        <KeyPicker
                                            keys={availableKeys.keys}
                                            value={chord.key ?? ""}
                                            onChange={(k) => setChordKey(ci, k || null)}
                                        />
                                    </div>
                                ))}
                            </div>
                        </ScrollArea>
                        <Button
                            variant="outline"
                            size="sm"
                            onClick={addChord}
                            className="w-full gap-1.5"
                        >
                            <Plus className="h-3.5 w-3.5" />
                            Add chord (sequence)
                        </Button>
                    </TabsContent>

                    {/* ── Media Tab ── */}
                    <TabsContent value="media" className="mt-4">
                        <Label className="text-xs mb-2 block text-muted-foreground">
                            Media Key
                        </Label>
                        <div className="grid grid-cols-2 gap-1.5">
                            {availableKeys.media.map((m) => (
                                <button
                                    key={m}
                                    onClick={() => setMediaCode(m)}
                                    className={cn(
                                        "px-3 py-2 rounded-md text-sm border transition-all text-left",
                                        mediaCode === m
                                            ? "bg-primary text-primary-foreground border-primary"
                                            : "bg-muted/50 text-foreground border-border hover:border-primary/40"
                                    )}
                                >
                                    {m}
                                </button>
                            ))}
                        </div>
                    </TabsContent>

                    {/* ── Mouse Tab ── */}
                    <TabsContent value="mouse" className="mt-4 space-y-4">
                        {/* Action type */}
                        <div>
                            <Label className="text-xs mb-2 block text-muted-foreground">
                                Action type
                            </Label>
                            <div className="flex flex-wrap gap-1.5">
                                {(["click", "wheel", "move", "drag"] as MouseActionType[]).map((a) => (
                                    <button
                                        key={a}
                                        onClick={() => setMouseActionType(a)}
                                        className={cn(
                                            "px-3 py-1.5 rounded-md text-sm border transition-all",
                                            mouseActionType === a
                                                ? "bg-primary text-primary-foreground border-primary"
                                                : "bg-muted/50 text-foreground border-border hover:border-primary/40"
                                        )}
                                    >
                                        {a}
                                    </button>
                                ))}
                            </div>
                        </div>

                        {/* Action-specific controls */}
                        {mouseActionType === "click" && (
                            <div>
                                <Label className="text-xs mb-1.5 block text-muted-foreground">Buttons</Label>
                                <div className="flex gap-1.5">
                                    {availableKeys.mouse_buttons.map((btn) => (
                                        <button
                                            key={btn}
                                            onClick={() => toggleMouseButton(clickState.buttons, btn, (b) => setClickState({ buttons: b }))}
                                            className={cn(
                                                "px-3 py-1.5 rounded-md text-sm border transition-all",
                                                clickState.buttons.includes(btn)
                                                    ? "bg-primary text-primary-foreground border-primary"
                                                    : "bg-muted/50 text-foreground border-border hover:border-primary/40"
                                            )}
                                        >
                                            {btn}
                                        </button>
                                    ))}
                                </div>
                            </div>
                        )}

                        {mouseActionType === "wheel" && (
                            <div>
                                <Label className="text-xs mb-1.5 block text-muted-foreground">
                                    Amount <span className="text-[10px]">(positive = up, negative = down)</span>
                                </Label>
                                <input
                                    type="number"
                                    className="w-32 rounded-md border border-border bg-muted/30 px-3 py-1.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-primary/40"
                                    value={wheelState.amount}
                                    onChange={(e) => setWheelState({ amount: parseInt(e.target.value) || 0 })}
                                />
                            </div>
                        )}

                        {mouseActionType === "move" && (
                            <div className="flex gap-3">
                                <div>
                                    <Label className="text-xs mb-1.5 block text-muted-foreground">dx</Label>
                                    <input
                                        type="number"
                                        className="w-24 rounded-md border border-border bg-muted/30 px-3 py-1.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-primary/40"
                                        value={moveState.dx}
                                        onChange={(e) => setMoveState((s) => ({ ...s, dx: parseInt(e.target.value) || 0 }))}
                                    />
                                </div>
                                <div>
                                    <Label className="text-xs mb-1.5 block text-muted-foreground">dy</Label>
                                    <input
                                        type="number"
                                        className="w-24 rounded-md border border-border bg-muted/30 px-3 py-1.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-primary/40"
                                        value={moveState.dy}
                                        onChange={(e) => setMoveState((s) => ({ ...s, dy: parseInt(e.target.value) || 0 }))}
                                    />
                                </div>
                            </div>
                        )}

                        {mouseActionType === "drag" && (
                            <div className="space-y-3">
                                <div>
                                    <Label className="text-xs mb-1.5 block text-muted-foreground">Buttons</Label>
                                    <div className="flex gap-1.5">
                                        {availableKeys.mouse_buttons.map((btn) => (
                                            <button
                                                key={btn}
                                                onClick={() => toggleMouseButton(dragState.buttons, btn, (b) => setDragState((s) => ({ ...s, buttons: b })))}
                                                className={cn(
                                                    "px-3 py-1.5 rounded-md text-sm border transition-all",
                                                    dragState.buttons.includes(btn)
                                                        ? "bg-primary text-primary-foreground border-primary"
                                                        : "bg-muted/50 text-foreground border-border hover:border-primary/40"
                                                )}
                                            >
                                                {btn}
                                            </button>
                                        ))}
                                    </div>
                                </div>
                                <div className="flex gap-3">
                                    <div>
                                        <Label className="text-xs mb-1.5 block text-muted-foreground">dx</Label>
                                        <input
                                            type="number"
                                            className="w-24 rounded-md border border-border bg-muted/30 px-3 py-1.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-primary/40"
                                            value={dragState.dx}
                                            onChange={(e) => setDragState((s) => ({ ...s, dx: parseInt(e.target.value) || 0 }))}
                                        />
                                    </div>
                                    <div>
                                        <Label className="text-xs mb-1.5 block text-muted-foreground">dy</Label>
                                        <input
                                            type="number"
                                            className="w-24 rounded-md border border-border bg-muted/30 px-3 py-1.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-primary/40"
                                            value={dragState.dy}
                                            onChange={(e) => setDragState((s) => ({ ...s, dy: parseInt(e.target.value) || 0 }))}
                                        />
                                    </div>
                                </div>
                            </div>
                        )}

                        {/* Optional keyboard modifier */}
                        {(mouseActionType === "click" || mouseActionType === "wheel") && (
                            <div>
                                <Label className="text-xs mb-1.5 block text-muted-foreground">
                                    Keyboard modifier (optional)
                                </Label>
                                <div className="flex flex-wrap gap-1.5">
                                    {availableKeys.mouse_modifiers.map((mod) => (
                                        <button
                                            key={mod}
                                            onClick={() => setMouseModifier(mouseModifier === mod ? "" : mod)}
                                            className={cn(
                                                "px-2 py-1 rounded-md text-xs font-medium border transition-all",
                                                mouseModifier === mod
                                                    ? "bg-primary text-primary-foreground border-primary"
                                                    : "bg-muted/50 text-muted-foreground border-border hover:border-primary/40"
                                            )}
                                        >
                                            {mod}
                                        </button>
                                    ))}
                                </div>
                            </div>
                        )}
                    </TabsContent>
                </Tabs>

                {/* Preview */}
                {macro && (
                    <div className="flex items-center gap-2 rounded-md bg-muted/50 border border-border p-2.5 mt-2">
                        <span className="text-xs text-muted-foreground">Result:</span>
                        <Badge variant="secondary" className="font-mono text-xs">
                            {macroToDisplay(macro)}
                        </Badge>
                    </div>
                )}

                <DialogFooter className="gap-2 mt-2">
                    {currentBinding && (
                        <Button
                            variant="destructive"
                            size="sm"
                            onClick={() => { onClear(); onOpenChange(false); }}
                            className="gap-1.5 mr-auto"
                        >
                            <Trash2 className="h-3.5 w-3.5" />
                            Clear
                        </Button>
                    )}
                    <Button variant="outline" size="sm" onClick={() => onOpenChange(false)}>
                        Cancel
                    </Button>
                    <Button size="sm" onClick={handleSave} disabled={!macro}>
                        Apply
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    );
}

// ── Searchable key picker ─────────────────────────────────────────────────────

function KeyPicker({
    keys,
    value,
    onChange,
}: {
    keys: string[];
    value: string;
    onChange: (key: string) => void;
}) {
    const [open, setOpen] = useState(false);

    return (
        <div>
            <Label className="text-xs mb-1.5 block text-muted-foreground">Key</Label>
            <Popover open={open} onOpenChange={setOpen}>
                <PopoverTrigger asChild>
                    <Button
                        variant="outline"
                        role="combobox"
                        className="w-full justify-between font-mono text-sm"
                    >
                        {value || "Select key…"}
                        <ChevronDown className="ml-2 h-4 w-4 shrink-0 opacity-50" />
                    </Button>
                </PopoverTrigger>
                <PopoverContent className="w-[240px] p-0" align="start">
                    <Command>
                        <CommandInput placeholder="Search keys…" />
                        <CommandList>
                            <CommandEmpty>No key found.</CommandEmpty>
                            <CommandGroup>
                                {keys.map((k) => (
                                    <CommandItem
                                        key={k}
                                        value={k}
                                        onSelect={(v) => {
                                            onChange(v);
                                            setOpen(false);
                                        }}
                                        className="font-mono text-sm"
                                    >
                                        <Check
                                            className={cn(
                                                "mr-2 h-4 w-4",
                                                value === k ? "opacity-100" : "opacity-0"
                                            )}
                                        />
                                        {k}
                                    </CommandItem>
                                ))}
                            </CommandGroup>
                        </CommandList>
                    </Command>
                </PopoverContent>
            </Popover>
        </div>
    );
}
