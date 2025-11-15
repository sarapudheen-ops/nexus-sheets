import React from 'react';

interface RibbonTabsProps {
  activeTab: string;
  setActiveTab: (tab: string) => void;
}

const RibbonTabs: React.FC<RibbonTabsProps> = ({ activeTab, setActiveTab }) => {
  const tabs = ["File", "Home", "Insert", "Page Layout", "Formulas", "Data", "Review", "View"];

  return (
    <div className="flex items-center border-b border-gray-200 dark:border-gray-700">
      {tabs.map((tab) => (
        <button
          key={tab}
          onClick={() => setActiveTab(tab)}
          className={`px-4 py-2 text-sm font-medium ${
            activeTab === tab
              ? "border-b-2 border-blue-500 text-blue-500"
              : "text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-200"
          }`}
        >
          {tab}
        </button>
      ))}
    </div>
  );
};

export default RibbonTabs;
