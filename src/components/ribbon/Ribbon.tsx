import React, { useState } from 'react';
import QuickAccessToolbar from './QuickAccessToolbar';
import RibbonTabs from './RibbonTabs';
import FileMenu from './FileMenu';
// Import group components once they are created
import ClipboardGroup from './ClipboardGroup';
import FontGroup from './FontGroup';
import AlignmentGroup from './AlignmentGroup';
import NumberGroup from './NumberGroup';
import EditingGroup from './EditingGroup';
import ChartGroup from './ChartGroup';

interface RibbonProps {
  sheetId: string;
  selectedCell: { row: number; col: number } | null;
  onFormatApplied: () => void;
  onNewSheet: () => void;
  onOpen: () => void;
  onSave: () => void;
  onExport: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onFindReplace: () => void;
  onAddChart: () => void;
  onPrint: () => void;
}

const Ribbon: React.FC<RibbonProps> = (props) => {
  const [activeTab, setActiveTab] = useState('Home');

  const renderActiveTabContent = () => {
    switch (activeTab) {
      case 'Home':
        return (
          <div className="p-2 flex space-x-4">
            <ClipboardGroup sheetId={props.sheetId} selectedCell={props.selectedCell} />
            <div className="border-l border-gray-300 dark:border-gray-600 h-24"></div>
            <FontGroup sheetId={props.sheetId} selectedCell={props.selectedCell} onFormatApplied={props.onFormatApplied} />
            <div className="border-l border-gray-300 dark:border-gray-600 h-24"></div>
            <AlignmentGroup sheetId={props.sheetId} selectedCell={props.selectedCell} onFormatApplied={props.onFormatApplied}/>
            <div className="border-l border-gray-300 dark:border-gray-600 h-24"></div>
            <NumberGroup sheetId={props.sheetId} selectedCell={props.selectedCell} onFormatApplied={props.onFormatApplied}/>
            <div className="border-l border-gray-300 dark:border-gray-600 h-24"></div>
            <EditingGroup onFindReplace={props.onFindReplace} />
          </div>
        );
      case 'Insert':
        return (
          <div className="p-2 flex space-x-4">
            <ChartGroup onAddChart={props.onAddChart} />
          </div>
        );
      case 'File':
        return <FileMenu onNewSheet={props.onNewSheet} onOpen={props.onOpen} onSave={props.onSave} onExport={props.onExport} onPrint={props.onPrint} />;
      default:
        return null;
    }
  };

  return (
    <div className="bg-gray-100 dark:bg-gray-800 shadow-md text-gray-900 dark:text-gray-100 relative">
      <div className="flex justify-between items-center px-4 py-1 border-b border-gray-200 dark:border-gray-700">
        <QuickAccessToolbar onSave={props.onSave} onUndo={props.onUndo} onRedo={props.onRedo} />
        <div className="flex-1 flex justify-center">
          <RibbonTabs activeTab={activeTab} setActiveTab={setActiveTab} />
        </div>
        <div className="flex items-center">
          <input
            type="text"
            placeholder="Tell me what you want to do..."
            className="px-2 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded-sm bg-white dark:bg-gray-700"
          />
        </div>
      </div>
      {renderActiveTabContent()}
    </div>
  );
};

export default Ribbon;
