import React from 'react';

interface FileMenuProps {
  onNewSheet: () => void;
  onOpen: () => void;
  onSave: () => void;
  onExport: () => void;
  onPrint: () => void;
}

const FileMenu: React.FC<FileMenuProps> = ({ onNewSheet, onOpen, onSave, onExport, onPrint }) => {
  return (
    <div className="absolute top-full left-0 bg-gray-100 dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-b-md shadow-lg z-10">
      <div className="p-2">
        <button onClick={onNewSheet} className="w-full text-left px-4 py-2 text-sm text-gray-700 dark:text-gray-200 hover:bg-gray-200 dark:hover:bg-gray-700">New Sheet</button>
        <button onClick={onOpen} className="w-full text-left px-4 py-2 text-sm text-gray-700 dark:text-gray-200 hover:bg-gray-200 dark:hover:bg-gray-700">Open</button>
        <button onClick={onSave} className="w-full text-left px-4 py-2 text-sm text-gray-700 dark:text-gray-200 hover:bg-gray-200 dark:hover:bg-gray-700">Save</button>
        <button onClick={onExport} className="w-full text-left px-4 py-2 text-sm text-gray-700 dark:text-gray-200 hover:bg-gray-200 dark:hover:bg-gray-700">Export</button>
        <button onClick={onPrint} className="w-full text-left px-4 py-2 text-sm text-gray-700 dark:text-gray-200 hover:bg-gray-200 dark:hover:bg-gray-700">Print</button>
      </div>
    </div>
  );
};

export default FileMenu;
