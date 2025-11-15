import React from 'react';

interface QuickAccessToolbarProps {
  onSave: () => void;
  onUndo: () => void;
  onRedo: () => void;
}

const QuickAccessToolbar: React.FC<QuickAccessToolbarProps> = ({ onSave, onUndo, onRedo }) => {
  return (
    <div className="flex items-center space-x-2">
      <button onClick={onSave} title="Save" className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">
        💾
      </button>
      <button onClick={onUndo} title="Undo" className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">
        ↩️
      </button>
      <button onClick={onRedo} title="Redo" className="p-1 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">
        ↪️
      </button>
    </div>
  );
};

export default QuickAccessToolbar;
