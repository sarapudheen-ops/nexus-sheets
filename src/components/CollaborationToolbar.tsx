import React, { useState, useEffect, useCallback } from 'react';
import Button from './ui/Button';
import Modal from './ui/Modal';
import Input from './ui/Input';
import LoadingSpinner from './ui/LoadingSpinner';
import { useToast } from '../hooks/useToast';
import { CollaborationManager, UserPresence } from '../utils/CollaborationManager';

interface CollaborationToolbarProps {
  collaborationManager: CollaborationManager | null;
  isCollaborationActive: boolean;
  onStartCollaboration: () => void;
  onStopCollaboration: () => void;
}

export const CollaborationToolbar: React.FC<CollaborationToolbarProps> = ({
  collaborationManager,
  isCollaborationActive,
  onStartCollaboration,
  onStopCollaboration,
}) => {
  const [users, setUsers] = useState<UserPresence[]>([]);
  const [isShareModalOpen, setIsShareModalOpen] = useState(false);
  const [shareLink, setShareLink] = useState('');
  const [isGeneratingLink, setIsGeneratingLink] = useState(false);
  const { showToast } = useToast();

  // Update users list periodically
  useEffect(() => {
    if (!collaborationManager || !isCollaborationActive) {
      setUsers([]);
      return;
    }

    const updateUsers = async () => {
      try {
        const activeUsers = await collaborationManager.getActiveUsers();
        setUsers(activeUsers);
      } catch (error) {
        console.error('Failed to get active users:', error);
      }
    };

    // Initial load
    updateUsers();

    // Update every 10 seconds
    const interval = setInterval(updateUsers, 10000);

    return () => clearInterval(interval);
  }, [collaborationManager, isCollaborationActive]);

  // Listen for presence updates
  useEffect(() => {
    if (!collaborationManager) return;

    const unsubscribe = collaborationManager.onPresenceUpdate((presence) => {
      setUsers(prevUsers => {
        const existingIndex = prevUsers.findIndex(u => u.user_id === presence.user_id);
        if (existingIndex >= 0) {
          const updated = [...prevUsers];
          if (presence.is_active) {
            updated[existingIndex] = presence;
          } else {
            updated.splice(existingIndex, 1);
          }
          return updated;
        } else if (presence.is_active) {
          return [...prevUsers, presence];
        }
        return prevUsers;
      });
    });

    return unsubscribe;
  }, [collaborationManager]);

  // Generate share link
  const generateShareLink = useCallback(async () => {
    if (!collaborationManager) return;

    setIsGeneratingLink(true);
    try {
      const sessionInfo = collaborationManager.getSessionInfo();
      if (sessionInfo.sessionId) {
        // In a real implementation, this would generate a proper share link
        const link = `${window.location.origin}/collaborate/${sessionInfo.sessionId}`;
        setShareLink(link);
      }
    } catch (error) {
      showToast({ message: 'Failed to generate share link', type: 'error' });
    } finally {
      setIsGeneratingLink(false);
    }
  }, [collaborationManager, showToast]);

  // Copy share link to clipboard
  const copyShareLink = useCallback(async () => {
    try {
      await navigator.clipboard.writeText(shareLink);
      showToast({ message: 'Share link copied to clipboard', type: 'success' });
    } catch (error) {
      showToast({ message: 'Failed to copy link', type: 'error' });
    }
  }, [shareLink, showToast]);

  // Open share modal
  const openShareModal = useCallback(() => {
    setIsShareModalOpen(true);
    generateShareLink();
  }, [generateShareLink]);

  return (
    <>
      <div className="flex items-center gap-3 px-4 py-2 bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700">
        {/* Collaboration Status */}
        <div className="flex items-center gap-2">
          <div
            className={`w-3 h-3 rounded-full ${
              isCollaborationActive ? 'bg-green-400' : 'bg-gray-400'
            }`}
          />
          <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
            {isCollaborationActive ? 'Collaboration Active' : 'Collaboration Inactive'}
          </span>
        </div>

        {/* Active Users Count */}
        {isCollaborationActive && users.length > 0 && (
          <div className="flex items-center gap-2">
            <svg className="w-4 h-4 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197m13.5-9a2.5 2.5 0 11-5 0 2.5 2.5 0 015 0z" />
            </svg>
            <span className="text-sm text-gray-600 dark:text-gray-400">
              {users.length} user{users.length !== 1 ? 's' : ''} online
            </span>
          </div>
        )}

        {/* User Avatars */}
        {isCollaborationActive && users.length > 0 && (
          <div className="flex -space-x-2">
            {users.slice(0, 5).map(user => (
              <div
                key={user.user_id}
                className="w-8 h-8 rounded-full border-2 border-white dark:border-gray-800 flex items-center justify-center text-xs font-medium text-white"
                style={{ backgroundColor: user.user_color }}
                title={user.user_name}
              >
                {user.user_name.charAt(0).toUpperCase()}
              </div>
            ))}
            {users.length > 5 && (
              <div className="w-8 h-8 rounded-full border-2 border-white dark:border-gray-800 bg-gray-500 flex items-center justify-center text-xs font-medium text-white">
                +{users.length - 5}
              </div>
            )}
          </div>
        )}

        <div className="flex-1" />

        {/* Action Buttons */}
        <div className="flex items-center gap-2">
          {isCollaborationActive ? (
            <>
              <Button
                size="sm"
                variant="outline"
                onClick={openShareModal}
              >
                Share
              </Button>
              <Button
                size="sm"
                variant="secondary"
                onClick={onStopCollaboration}
              >
                Stop Collaboration
              </Button>
            </>
          ) : (
            <Button
              size="sm"
              onClick={onStartCollaboration}
            >
              Start Collaboration
            </Button>
          )}
        </div>
      </div>

      {/* Share Modal */}
      <Modal
        isOpen={isShareModalOpen}
        onClose={() => setIsShareModalOpen(false)}
        title="Share Spreadsheet"
      >
        <div className="space-y-4">
          <p className="text-gray-600 dark:text-gray-400">
            Share this link with others to collaborate on this spreadsheet in real-time.
          </p>

          {isGeneratingLink ? (
            <div className="flex items-center justify-center py-8">
              <LoadingSpinner size="md" />
            </div>
          ) : (
            <div className="space-y-3">
              <Input
                label="Share Link"
                value={shareLink}
                readOnly
                className="font-mono text-sm"
              />

              <div className="flex gap-2">
                <Button
                  onClick={copyShareLink}
                  className="flex-1"
                >
                  Copy Link
                </Button>
                <Button
                  variant="outline"
                  onClick={() => {
                    // Open email client with share link
                    const subject = encodeURIComponent('Collaborate on Spreadsheet');
                    const body = encodeURIComponent(`Join me to collaborate on this spreadsheet: ${shareLink}`);
                    window.open(`mailto:?subject=${subject}&body=${body}`);
                  }}
                >
                  Email
                </Button>
              </div>
            </div>
          )}

          {/* Collaboration Features */}
          <div className="border-t border-gray-200 dark:border-gray-700 pt-4">
            <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">
              Collaboration Features
            </h4>
            <ul className="text-sm text-gray-600 dark:text-gray-400 space-y-1">
              <li>• Real-time cell editing and formula updates</li>
              <li>• Live cursor tracking and user presence</li>
              <li>• Automatic conflict resolution</li>
              <li>• Synchronized formatting changes</li>
              <li>• Sheet creation and management</li>
            </ul>
          </div>

          {/* Active Collaborators */}
          {users.length > 0 && (
            <div className="border-t border-gray-200 dark:border-gray-700 pt-4">
              <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">
                Active Collaborators
              </h4>
              <div className="space-y-2">
                {users.map(user => (
                  <div key={user.user_id} className="flex items-center gap-3">
                    <div
                      className="w-6 h-6 rounded-full flex items-center justify-center text-xs font-medium text-white"
                      style={{ backgroundColor: user.user_color }}
                    >
                      {user.user_name.charAt(0).toUpperCase()}
                    </div>
                    <div className="flex-1">
                      <div className="text-sm font-medium text-gray-900 dark:text-gray-100">
                        {user.user_name}
                      </div>
                      <div className="text-xs text-gray-500 dark:text-gray-400">
                        {user.current_sheet ? `On ${user.current_sheet}` : 'Browsing'}
                      </div>
                    </div>
                    <div className="w-2 h-2 bg-green-400 rounded-full" />
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      </Modal>
    </>
  );
};

export default CollaborationToolbar;
