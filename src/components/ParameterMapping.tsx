import { useState } from "react";
import { DndContext, DragOverlay, useDraggable, useDroppable } from "@dnd-kit/core";
import type { DragEndEvent, DragStartEvent } from "@dnd-kit/core";
import type { Template, TemplateParam, ContactListInfo } from "../types/templates";
import { X } from "lucide-react";

interface ParameterMappingProps {
  template: Template;
  contactLists: ContactListInfo[];
  selectedList: string | null;
  onSelectList: (name: string) => void;
  mappedParams: Record<string, string>;
  onMapParam: (paramName: string, columnName: string) => void;
}

// Draggable column chip
function DraggableColumn({ name, isMapped }: { name: string; isMapped: boolean }) {
  const { attributes, listeners, setNodeRef, transform, isDragging } = useDraggable({ id: `col-${name}` });
  const style = transform ? {
    transform: `translate(${transform.x}px, ${transform.y}px)`,
    opacity: isDragging ? 0.5 : 1,
  } : undefined;

  return (
    <div ref={setNodeRef} {...listeners} {...attributes}
      className={`inline-flex items-center gap-1 px-3 py-1.5 rounded-md text-sm cursor-grab active:cursor-grabbing border transition-colors ${
        isMapped
          ? "bg-green-50 border-green-300 text-green-700 line-through opacity-60"
          : "bg-background border-input hover:border-primary hover:bg-accent"
      }`}
      style={style}
    >
      {name}
    </div>
  );
}

// Droppable param slot
function ParamSlot({ param, mappedColumn, onClear, isMatched }: {
  param: TemplateParam;
  mappedColumn: string | null;
  onClear: () => void;
  isMatched: boolean;
}) {
  const { isOver, setNodeRef } = useDroppable({ id: `param-${param.name}` });
  return (
    <div ref={setNodeRef}
      className={`flex items-center gap-3 p-3 rounded-lg border-2 transition-colors ${
        isOver ? "border-primary bg-primary/5" : mappedColumn ? "border-green-300 bg-green-50/50" : "border-dashed border-muted-foreground/30"
      }`}
    >
      <div className="flex-1 min-w-0">
        <div className="text-sm font-medium">{param.name}</div>
        {param.desc && <div className="text-xs text-muted-foreground truncate">{param.desc}</div>}
        <div className="flex gap-2 mt-1">
          {param.param_type && (
            <span className="text-[10px] bg-muted px-1.5 py-0.5 rounded text-muted-foreground">{param.param_type}</span>
          )}
          {!param.optional && (
            <span className="text-[10px] bg-red-50 text-red-600 px-1.5 py-0.5 rounded">Required</span>
          )}
        </div>
      </div>
      <div className="flex items-center gap-2">
        {mappedColumn ? (
          <>
            <span className="text-sm font-medium text-green-700">{mappedColumn}</span>
            {isMatched && <span className="text-[10px] bg-green-100 text-green-700 px-1.5 rounded">Auto</span>}
            <button onClick={onClear} className="p-1 hover:bg-muted rounded">
              <X className="h-3 w-3 text-muted-foreground" />
            </button>
          </>
        ) : (
          <span className="text-xs text-muted-foreground">Drop column here</span>
        )}
      </div>
    </div>
  );
}

export function ParameterMapping({
  template, contactLists, selectedList, onSelectList, mappedParams, onMapParam
}: ParameterMappingProps) {
  const [activeDragId, setActiveDragId] = useState<string | null>(null);
  const currentList = contactLists.find(l => l.name === selectedList);
  const headers = currentList?.headers ?? [];

  // Auto-mapping heuristic: try to match column names to param names (case-insensitive)
  const autoMappings: Record<string, string> = {};
  if (currentList) {
    for (const param of template.params) {
      const match = headers.find(h => h.toLowerCase() === param.name.toLowerCase());
      if (match) autoMappings[param.name] = match;
    }
  }

  const handleDragEnd = (event: DragEndEvent) => {
    setActiveDragId(null);
    const { active, over } = event;
    if (!over || !active) return;

    const columnName = String(active.id).replace("col-", "");
    const paramName = String(over.id).replace("param-", "");

    // Verify param exists in template
    if (template.params.some(p => p.name === paramName) && headers.includes(columnName)) {
      onMapParam(paramName, columnName);
    }
  };

  const handleDragStart = (event: DragStartEvent) => {
    setActiveDragId(String(event.active.id));
  };

  const isColumnMapped = (col: string) => Object.values(mappedParams).includes(col);

  return (
    <div className="space-y-4 rounded-lg border p-6">
      <div className="flex items-center justify-between">
        <h3 className="text-lg font-semibold">Parameter Mapping</h3>
        {/* Contact list selector */}
        <select
          value={selectedList ?? ""}
          onChange={e => onSelectList(e.target.value)}
          className="rounded-md border border-input bg-background px-3 py-1.5 text-sm"
        >
          {contactLists.map(list => (
            <option key={list.name} value={list.name}>
              {list.name} ({list.contacts_count} contacts)
            </option>
          ))}
        </select>
      </div>

      {currentList ? (
        <DndContext onDragStart={handleDragStart} onDragEnd={handleDragEnd}>
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
            {/* Left: Available columns (draggable) */}
            <div>
              <h4 className="text-sm font-medium text-muted-foreground mb-3">Available Columns</h4>
              <div className="flex flex-wrap gap-2">
                {headers.map(h => (
                  <DraggableColumn key={h} name={h} isMapped={isColumnMapped(h)} />
                ))}
              </div>
              <p className="text-xs text-muted-foreground mt-2">
                Drag a column name onto a parameter slot below to map it
              </p>
            </div>

            {/* Right: Template params (droppable) */}
            <div>
              <h4 className="text-sm font-medium text-muted-foreground mb-3">Template Parameters</h4>
              <div className="space-y-2">
                {template.params.map(param => (
                  <ParamSlot
                    key={param.name}
                    param={param}
                    mappedColumn={mappedParams[param.name] ?? null}
                    isMatched={(autoMappings[param.name] === mappedParams[param.name]) && !!autoMappings[param.name]}
                    onClear={() => onMapParam(param.name, "")}
                  />
                ))}
              </div>
            </div>
          </div>

          <DragOverlay>
            {activeDragId && activeDragId.startsWith("col-") ? (
              <div className="inline-flex items-center gap-1 px-3 py-1.5 rounded-md text-sm bg-primary text-primary-foreground shadow-lg">
                {activeDragId.replace("col-", "")}
              </div>
            ) : null}
          </DragOverlay>
        </DndContext>
      ) : (
        <p className="text-sm text-muted-foreground">Select a contact list above to see available columns</p>
      )}

      {/* Mapping summary */}
      <div className="border-t pt-4 mt-4">
        <div className="flex items-center justify-between text-sm">
          <span className="text-muted-foreground">
            {Object.keys(mappedParams).filter(k => mappedParams[k]).length} / {template.params.length} parameters mapped
          </span>
          <span className="text-xs text-muted-foreground">
            {template.params.length === 0 ? "No parameters needed" :
             Object.keys(mappedParams).filter(k => mappedParams[k]).length === template.params.length ? "All mapped ✓" :
             `${template.params.length - Object.keys(mappedParams).filter(k => mappedParams[k]).length} remaining`}
          </span>
        </div>
      </div>
    </div>
  );
}
