import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Button } from "@/components/ui/button";
import { Plus, X } from "lucide-react";
import type { LayerConfig } from "@/types";

interface LayerTabsProps {
    layers: LayerConfig[];
    currentLayerIdx: number;
    onSelectLayer: (idx: number) => void;
    onAddLayer: () => void;
    onRemoveLayer: (idx: number) => void;
}

export function LayerTabs({
    layers,
    currentLayerIdx,
    onSelectLayer,
    onAddLayer,
    onRemoveLayer,
}: LayerTabsProps) {
    return (
        <Tabs
            value={String(currentLayerIdx)}
            onValueChange={(v) => onSelectLayer(Number(v))}
        >
            <div className="flex items-center gap-2">
                <TabsList className="bg-muted/50">
                    {layers.map((_, i) => (
                        <TabsTrigger
                            key={i}
                            value={String(i)}
                            className="relative data-[state=active]:bg-primary data-[state=active]:text-primary-foreground"
                        >
                            Layer {i + 1}
                            {layers.length > 1 && (
                                <button
                                    onClick={(e) => {
                                        e.stopPropagation();
                                        onRemoveLayer(i);
                                    }}
                                    className="ml-1.5 -mr-0.5 opacity-50 hover:opacity-100 transition-opacity"
                                >
                                    <X className="h-3 w-3" />
                                </button>
                            )}
                        </TabsTrigger>
                    ))}
                </TabsList>
                <Button
                    variant="ghost"
                    size="icon"
                    className="h-8 w-8"
                    onClick={onAddLayer}
                >
                    <Plus className="h-4 w-4" />
                </Button>
            </div>
            {/* TabsContent just acts as a slot — actual content is rendered by the parent */}
            {layers.map((_, i) => (
                <TabsContent key={i} value={String(i)} className="mt-0" />
            ))}
        </Tabs>
    );
}
