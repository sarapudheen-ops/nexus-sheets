import React, { useState, useEffect, useCallback } from 'react';
import { UserPresence, SelectionRange } from '../utils/CollaborationManager';

interface UserPresenceIndicatorsProps {
  users: UserPresence[];
  currentSheetId: string;
  onUserClick?: (user: UserPresence) => void;
}

interface CellCursor {
  user: UserPresence;
  row: number;
  col: number;
}

interface RangeSelection {
  user: UserPresence;
  range: SelectionRange;
}

export const UserPresenceIndicators: React.FC<UserPresenceIndicatorsProps> = ({
  users,
  currentSheetId,
  onUserClick,
}) => {
  const [cellCursors, setCellCursors] = useState<CellCursor[]>([]);
  const [rangeSelections, setRangeSelections] = useState<RangeSelection[]>([]);

  // Update cursors and selections when users change
  useEffect(() => {
    const cursors: CellCursor[] = [];
    const selections: RangeSelection[] = [];

    users.forEach(user => {
      if (user.is_active && user.current_sheet === currentSheetId) {
        // Add cell cursor if user has a current cell
        if (user.current_cell) {
          cursors.push({
            user,
            row: user.current_cell[0],
            col: user.current_cell[1],
          });
        }

        // Add range selection if user has a selection
        if (user.selection_range) {
          selections.push({
            user,
            range: user.selection_range,
          });
        }
      }
    });

    setCellCursors(cursors);
    setRangeSelections(selections);
  }, [users, currentSheetId]);

  // Get active users for the current sheet
  const activeUsers = users.filter(
    user => user.is_active && user.current_sheet === currentSheetId
  );

  // Format last seen time
  const formatLastSeen = useCallback((timestamp: number) => {
    const now = Date.now();
    const diff = now - timestamp;
    
    if (diff < 60000) return 'Just now';
    if (diff < 3600000) return `${Math.floor(diff / 60000)}m ago`;
    if (diff < 86400000) return `${Math.floor(diff / 3600000)}h ago`;
    return `${Math.floor(diff / 86400000)}d ago`;
  }, []);

  return (
    <>
      {/* User List */}
      <div className="flex items-center gap-2 p-2 bg-gray-50 dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700">
        <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
          Collaborators:
        </span>
        
        <div className="flex items-center gap-1">
          {activeUsers.length === 0 ? (
            <span className="text-sm text-gray-500 dark:text-gray-400">
              No active collaborators
            </span>
          ) : (
            activeUsers.map(user => (
              <div
                key={user.user_id}
                className="flex items-center gap-1 px-2 py-1 bg-white dark:bg-gray-700 rounded-full border border-gray-200 dark:border-gray-600 cursor-pointer hover:bg-gray-100 dark:hover:bg-gray-600 transition-colors"
                onClick={() => onUserClick?.(user)}
                title={`${user.user_name} - ${formatLastSeen(user.last_seen)}`}
              >
                <div
                  className="w-3 h-3 rounded-full border-2 border-white dark:border-gray-800"
                  style={{ backgroundColor: user.user_color }}
                />
                <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
                  {user.user_name}
                </span>
                <div className="w-2 h-2 bg-green-400 rounded-full" />
              </div>
            ))
          )}
        </div>

        {activeUsers.length > 0 && (
          <span className="text-sm text-gray-500 dark:text-gray-400">
            ({activeUsers.length} online)
          </span>
        )}
      </div>

      {/* Cell Cursors */}
      {cellCursors.map(cursor => (
        <CellCursor
          key={`cursor-${cursor.user.user_id}`}
          cursor={cursor}
        />
      ))}

      {/* Range Selections */}
      {rangeSelections.map(selection => (
        <RangeSelectionOverlay
          key={`selection-${selection.user.user_id}`}
          selection={selection}
        />
      ))}
    </>
  );
};

interface CellCursorProps {
  cursor: CellCursor;
}

const CellCursor: React.FC<CellCursorProps> = ({ cursor }) => {
  const [position, setPosition] = useState<{ top: number; left: number } | null>(null);

  useEffect(() => {
    // Calculate position based on row and col
    // This would need to be integrated with the grid component's coordinate system
    const cellElement = document.querySelector(
      `[data-row="${cursor.row}"][data-col="${cursor.col}"]`
    ) as HTMLElement;

    if (cellElement) {
      const rect = cellElement.getBoundingClientRect();
      const gridContainer = document.querySelector('.grid-container');
      const containerRect = gridContainer?.getBoundingClientRect();

      if (containerRect) {
        setPosition({
          top: rect.top - containerRect.top,
          left: rect.left - containerRect.left,
        });
      }
    }
  }, [cursor.row, cursor.col]);

  if (!position) return null;

  return (
    <div
      className="absolute pointer-events-none z-50"
      style={{
        top: position.top - 2,
        left: position.left - 2,
      }}
    >
      {/* Cursor border */}
      <div
        className="absolute inset-0 border-2 rounded"
        style={{
          borderColor: cursor.user.user_color,
          width: 'calc(100% + 4px)',
          height: 'calc(100% + 4px)',
        }}
      />
      
      {/* User name label */}
      <div
        className="absolute -top-6 left-0 px-2 py-1 text-xs font-medium text-white rounded shadow-lg whitespace-nowrap"
        style={{ backgroundColor: cursor.user.user_color }}
      >
        {cursor.user.user_name}
      </div>
    </div>
  );
};

interface RangeSelectionOverlayProps {
  selection: RangeSelection;
}

const RangeSelectionOverlay: React.FC<RangeSelectionOverlayProps> = ({ selection }) => {
  const [bounds, setBounds] = useState<{
    top: number;
    left: number;
    width: number;
    height: number;
  } | null>(null);

  useEffect(() => {
    // Calculate bounds for the selection range
    const { range } = selection;
    const startCell = document.querySelector(
      `[data-row="${range.start_row}"][data-col="${range.start_col}"]`
    ) as HTMLElement;
    const endCell = document.querySelector(
      `[data-row="${range.end_row}"][data-col="${range.end_col}"]`
    ) as HTMLElement;

    if (startCell && endCell) {
      const startRect = startCell.getBoundingClientRect();
      const endRect = endCell.getBoundingClientRect();
      const gridContainer = document.querySelector('.grid-container');
      const containerRect = gridContainer?.getBoundingClientRect();

      if (containerRect) {
        const top = Math.min(startRect.top, endRect.top) - containerRect.top;
        const left = Math.min(startRect.left, endRect.left) - containerRect.left;
        const right = Math.max(startRect.right, endRect.right) - containerRect.left;
        const bottom = Math.max(startRect.bottom, endRect.bottom) - containerRect.top;

        setBounds({
          top,
          left,
          width: right - left,
          height: bottom - top,
        });
      }
    }
  }, [selection.range]);

  if (!bounds) return null;

  return (
    <div
      className="absolute pointer-events-none z-40"
      style={{
        top: bounds.top,
        left: bounds.left,
        width: bounds.width,
        height: bounds.height,
      }}
    >
      {/* Selection overlay */}
      <div
        className="absolute inset-0 border-2 rounded opacity-30"
        style={{
          backgroundColor: selection.user.user_color,
          borderColor: selection.user.user_color,
        }}
      />
      
      {/* Selection border */}
      <div
        className="absolute inset-0 border-2 rounded"
        style={{
          borderColor: selection.user.user_color,
        }}
      />
      
      {/* User name label */}
      <div
        className="absolute -top-6 left-0 px-2 py-1 text-xs font-medium text-white rounded shadow-lg whitespace-nowrap"
        style={{ backgroundColor: selection.user.user_color }}
      >
        {selection.user.user_name}
      </div>
    </div>
  );
};

export default UserPresenceIndicators;
