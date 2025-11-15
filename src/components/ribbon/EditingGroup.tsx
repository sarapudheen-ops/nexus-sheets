import React from 'react';

interface EditingGroupProps {
  onFindReplace: () => void;
}

const EditingGroup: React.FC<EditingGroupProps> = ({ onFindReplace }) => {
  return (
    <div className="flex flex-col items-center">
      <div className="flex">
        <button onClick={onFindReplace} className="flex flex-col items-center p-2 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">
          <span>🔍</span>
          <span>Find & Select</span>
        </button>
      </div>
      <span className="text-xs">Editing</span>
    </div>
  );
};

export default EditingGroup;
