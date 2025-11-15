import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface CellFormat {
  alignment?: {
    horizontal?: 'left' | 'center' | 'right';
    vertical?: 'top' | 'middle' | 'bottom';
  };
}

interface AlignmentGroupProps {
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied: () => void;
}

const AlignmentGroup: React.FC<AlignmentGroupProps> = ({ sheetId, selectedCell, onFormatApplied }) => {
  const [currentFormat, setCurrentFormat] = useState<CellFormat | null>(null);

  useEffect(() => {
    const fetchCellFormat = async () => {
      if (selectedCell) {
        try {
          const format = await invoke<CellFormat | null>("get_cell_format", {
            sheetId,
            row: selectedCell.row,
            col: selectedCell.col,
          });
          setCurrentFormat(format);
        } catch (error) {
          console.error("Failed to get cell format:", error);
          setCurrentFormat(null);
        }
      } else {
        setCurrentFormat(null);
      }
    };
    fetchCellFormat();
  }, [sheetId, selectedCell]);

  const applyFormat = async (format: object) => {
    if (!selectedCell) return;
    try {
      await invoke("set_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
        format: { alignment: format },
      });
      onFormatApplied();
      const newFormat = await invoke<CellFormat | null>("get_cell_format", {
        sheetId,
        row: selectedCell.row,
        col: selectedCell.col,
      });
      setCurrentFormat(newFormat);
    } catch (error) {
      console.error("Failed to apply format:", error);
    }
  };

  // Placeholder functions for features requiring new commands
  const handleIndent = () => console.log("Indent clicked");
  const handleOutdent = () => console.log("Outdent clicked");
  const handleMerge = () => console.log("Merge clicked");

  const horizontalAlign = currentFormat?.alignment?.horizontal;
  const verticalAlign = currentFormat?.alignment?.vertical;

  return (
    <div className="flex flex-col items-center">
      <div className="flex items-start space-x-2">
        <div className="flex flex-col space-y-1">
            <div className="flex items-center space-x-1">
                <button onClick={() => applyFormat({ vertical: 'top' })} className={`p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${verticalAlign === 'top' ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>Top</button>
                <button onClick={() => applyFormat({ vertical: 'middle' })} className={`p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${verticalAlign === 'middle' ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>Mid</button>
                <button onClick={() => applyFormat({ vertical: 'bottom' })} className={`p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${verticalAlign === 'bottom' ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>Bot</button>
            </div>
            <div className="flex items-center space-x-1">
                <button onClick={() => applyFormat({ horizontal: 'left' })} className={`p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${horizontalAlign === 'left' ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>Left</button>
                <button onClick={() => applyFormat({ horizontal: 'center' })} className={`p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${horizontalAlign === 'center' ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>Center</button>
                <button onClick={() => applyFormat({ horizontal: 'right' })} className={`p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded ${horizontalAlign === 'right' ? 'bg-gray-300 dark:bg-gray-600' : ''}`}>Right</button>
            </div>
        </div>
        <div className="flex flex-col space-y-1">
            <div className="flex items-center space-x-1">
                <button onClick={handleOutdent} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">Outdent</button>
                <button onClick={handleIndent} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">Indent</button>
            </div>
            <button onClick={handleMerge} className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">Merge & Center</button>
        </div>
      </div>
      <span className="text-xs mt-1">Alignment</span>
    </div>
  );
};

export default AlignmentGroup;
