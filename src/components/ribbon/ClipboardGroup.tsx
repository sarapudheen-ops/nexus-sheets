import React from 'react';
import { invoke } from '@tauri-apps/api/core';

interface ClipboardGroupProps {
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
}

const ClipboardGroup: React.FC<ClipboardGroupProps> = ({ sheetId, selectedCell }) => {
  const handleCut = async () => {
    if (!selectedCell) return;
    try {
      await invoke("cut_cells_to_clipboard", {
        sheetId,
        startRow: selectedCell.row,
        startCol: selectedCell.col,
        endRow: selectedCell.row,
        endCol: selectedCell.col,
      });
    } catch (error) {
      console.error("Failed to cut:", error);
    }
  };

  const handleCopy = async () => {
    if (!selectedCell) return;
    try {
      await invoke("copy_cells_to_clipboard", {
        sheetId,
        startRow: selectedCell.row,
        startCol: selectedCell.col,
        endRow: selectedCell.row,
        endCol: selectedCell.col,
      });
    } catch (error) {
      console.error("Failed to copy:", error);
    }
  };

  const handlePaste = async () => {
    if (!selectedCell) return;
    try {
      await invoke("paste_from_clipboard", {
        sheetId,
        targetRow: selectedCell.row,
        targetCol: selectedCell.col,
      });
    } catch (error) {
      console.error("Failed to paste:", error);
    }
  };

  return (
    <div className="flex flex-col items-center">
      <div className="flex">
        <button onClick={handlePaste} className="flex flex-col items-center p-2 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">
          <span>📋</span>
          <span>Paste</span>
        </button>
        <div className="flex flex-col">
          <button onClick={handleCut} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">✂️ Cut</button>
          <button onClick={handleCopy} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">📄 Copy</button>
        </div>
      </div>
      <span className="text-xs">Clipboard</span>
    </div>
  );
};

export default ClipboardGroup;
