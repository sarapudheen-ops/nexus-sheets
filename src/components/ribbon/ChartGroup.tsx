import React from 'react';

interface ChartGroupProps {
  onAddChart: () => void;
}

const ChartGroup: React.FC<ChartGroupProps> = ({ onAddChart }) => {
  return (
    <div className="flex flex-col items-center">
      <div className="flex">
        <button onClick={onAddChart} className="flex flex-col items-center p-2 hover:bg-gray-200 dark:hover:bg-gray-700 rounded">
          <span>📊</span>
          <span>Add Chart</span>
        </button>
      </div>
      <span className="text-xs">Charts</span>
    </div>
  );
};

export default ChartGroup;
