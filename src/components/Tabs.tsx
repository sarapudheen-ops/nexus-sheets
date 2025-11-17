import { useState } from "react";
import { SheetMetadata } from "../types";
import { Tabs, Menu, ColorPicker, TextInput, Button } from '@mantine/core';

interface TabsProps {
  sheets: SheetMetadata[];
  activeSheetId: string;
  onTabClick: (id: string) => void;
  onAddSheet: () => void;
  onDeleteSheet: (id: string) => void;
  onRenameSheet: (id: string, newName: string) => void;
  onReorderSheets: (sheetId: string, newIndex: number) => void;
  onDuplicateSheet: (id: string) => void;
  onHideSheet: (id: string) => void;
  onUnhideSheet: (id: string) => void;
  onSetTabColor: (id: string, color: string) => void;
  hiddenSheets?: string[]; // List of hidden sheet IDs
}

export default function SheetTabs({
  sheets,
  activeSheetId,
  onTabClick,
  onAddSheet,
  onDeleteSheet,
  onRenameSheet,
  onReorderSheets,
  onDuplicateSheet,
  onHideSheet,
  onUnhideSheet,
  onSetTabColor,
  hiddenSheets,
}: TabsProps) {
  const [renamingSheetId, setRenamingSheetId] = useState<string | null>(null);
  const [newSheetName, setNewSheetName] = useState("");

  const handleRename = (sheetId: string) => {
    if (newSheetName.trim()) {
      onRenameSheet(sheetId, newSheetName);
    }
    setRenamingSheetId(null);
  };

  return (
    <Tabs value={activeSheetId} onChange={(value) => onTabClick(value || "")}>
      <Tabs.List>
        {sheets.map((sheet, index) => (
          <Menu key={sheet.id} shadow="md" width={200}>
            <Menu.Target>
              <Tabs.Tab
                value={sheet.id}
                onDoubleClick={() => {
                  setRenamingSheetId(sheet.id);
                  setNewSheetName(sheet.name);
                }}
                draggable
                onDragStart={(e) => e.dataTransfer.setData("text/plain", sheet.id)}
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  const draggedId = e.dataTransfer.getData("text/plain");
                  onReorderSheets(draggedId, index);
                }}
              >
                {renamingSheetId === sheet.id ? (
                  <TextInput
                    value={newSheetName}
                    onChange={(e) => setNewSheetName(e.currentTarget.value)}
                    onBlur={() => handleRename(sheet.id)}
                    onKeyDown={(e) => e.key === 'Enter' && handleRename(sheet.id)}
                    autoFocus
                  />
                ) : (
                  sheet.name
                )}
              </Tabs.Tab>
            </Menu.Target>
            <Menu.Dropdown>
              <Menu.Item onClick={() => onDuplicateSheet(sheet.id)}>Duplicate</Menu.Item>
              <Menu.Item onClick={() => onHideSheet(sheet.id)}>Hide</Menu.Item>
              <Menu.Item>
                <ColorPicker onChange={(color) => onSetTabColor(sheet.id, color)} />
              </Menu.Item>
              <Menu.Item onClick={() => {
                setRenamingSheetId(sheet.id);
                setNewSheetName(sheet.name);
              }}>Rename</Menu.Item>
              <Menu.Item color="red" onClick={() => onDeleteSheet(sheet.id)}>Delete</Menu.Item>
            </Menu.Dropdown>
          </Menu>
        ))}
        <Button onClick={onAddSheet}>+</Button>
      </Tabs.List>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>Hidden Sheets</Button>
        </Menu.Target>
        <Menu.Dropdown>
          {hiddenSheets?.map((sheetId) => {
            const sheet = sheets.find((s) => s.id === sheetId);
            return (
              <Menu.Item key={sheetId} onClick={() => onUnhideSheet(sheetId)}>
                {sheet?.name}
              </Menu.Item>
            );
          })}
        </Menu.Dropdown>
      </Menu>
    </Tabs>
  );
}
