import { invoke } from '@tauri-apps/api/tauri';
import { listen } from '@tauri-apps/api/event';

export interface CollaborationOperation {
  CellEdit?: {
    sheet_id: string;
    row: number;
    col: number;
    old_value: string;
    new_value: string;
    formula?: string;
  };
  RangeEdit?: {
    sheet_id: string;
    start_row: number;
    start_col: number;
    end_row: number;
    end_col: number;
    operations: CellOperation[];
  };
  SheetCreate?: {
    sheet_id: string;
    sheet_name: string;
  };
  SheetDelete?: {
    sheet_id: string;
  };
  SheetRename?: {
    sheet_id: string;
    old_name: string;
    new_name: string;
  };
  FormatChange?: {
    sheet_id: string;
    row: number;
    col: number;
    format_type: string;
    format_value: string;
  };
}

export interface CellOperation {
  row: number;
  col: number;
  old_value: string;
  new_value: string;
}

export interface CollaborationEvent {
  id: string;
  user_id: string;
  user_name: string;
  operation: CollaborationOperation;
  timestamp: number;
  session_id: string;
}

export interface UserPresence {
  user_id: string;
  user_name: string;
  user_color: string;
  current_sheet?: string;
  current_cell?: [number, number];
  selection_range?: SelectionRange;
  last_seen: number;
  is_active: boolean;
}

export interface SelectionRange {
  start_row: number;
  start_col: number;
  end_row: number;
  end_col: number;
}

export interface CollaborationSession {
  session_id: string;
  workbook_id: string;
  created_at: number;
  users: Record<string, UserPresence>;
  is_active: boolean;
}

export type CollaborationEventHandler = (event: CollaborationEvent) => void;
export type PresenceUpdateHandler = (presence: UserPresence) => void;
export type ConflictHandler = (conflict: any) => void;

export class CollaborationManager {
  private sessionId?: string;
  private userId: string;
  private userName: string;
  private workbookId: string;
  private eventHandlers: CollaborationEventHandler[] = [];
  private presenceHandlers: PresenceUpdateHandler[] = [];
  private conflictHandlers: ConflictHandler[] = [];
  private isConnected = false;
  private heartbeatInterval?: number;
  private eventUnlisten?: () => void;
  private presenceUnlisten?: () => void;

  constructor(userId: string, userName: string, workbookId: string) {
    this.userId = userId;
    this.userName = userName;
    this.workbookId = workbookId;
  }

  /**
   * Start collaboration session
   */
  async startSession(): Promise<void> {
    try {
      // Create or join session
      this.sessionId = await invoke<string>('create_collaboration_session', {
        workbookId: this.workbookId,
      });

      // Join the session
      await invoke('join_collaboration_session', {
        sessionId: this.sessionId,
        userId: this.userId,
        userName: this.userName,
      });

      // Set up event listeners
      await this.setupEventListeners();

      // Start heartbeat
      this.startHeartbeat();

      this.isConnected = true;
      console.log(`Collaboration session started: ${this.sessionId}`);
    } catch (error) {
      console.error('Failed to start collaboration session:', error);
      throw error;
    }
  }

  /**
   * Stop collaboration session
   */
  async stopSession(): Promise<void> {
    if (!this.sessionId) return;

    try {
      // Leave session
      await invoke('leave_collaboration_session', {
        sessionId: this.sessionId,
        userId: this.userId,
      });

      // Clean up
      this.cleanup();
      this.isConnected = false;
      console.log('Collaboration session stopped');
    } catch (error) {
      console.error('Failed to stop collaboration session:', error);
    }
  }

  /**
   * Apply a collaboration operation
   */
  async applyOperation(operation: CollaborationOperation): Promise<void> {
    if (!this.sessionId || !this.isConnected) {
      throw new Error('Not connected to collaboration session');
    }

    try {
      await invoke('apply_collaboration_operation', {
        sessionId: this.sessionId,
        userId: this.userId,
        userName: this.userName,
        operation,
      });
    } catch (error) {
      console.error('Failed to apply collaboration operation:', error);
      throw error;
    }
  }

  /**
   * Update user presence
   */
  async updatePresence(
    currentSheet?: string,
    currentCell?: [number, number],
    selectionRange?: SelectionRange
  ): Promise<void> {
    if (!this.sessionId || !this.isConnected) return;

    try {
      await invoke('update_user_presence', {
        sessionId: this.sessionId,
        userId: this.userId,
        currentSheet,
        currentCell,
        selectionRange,
      });
    } catch (error) {
      console.error('Failed to update presence:', error);
    }
  }

  /**
   * Get active users in session
   */
  async getActiveUsers(): Promise<UserPresence[]> {
    if (!this.sessionId) return [];

    try {
      return await invoke<UserPresence[]>('get_active_users', {
        sessionId: this.sessionId,
      });
    } catch (error) {
      console.error('Failed to get active users:', error);
      return [];
    }
  }

  /**
   * Get collaboration events since timestamp
   */
  async getEventsSince(timestamp?: number): Promise<CollaborationEvent[]> {
    if (!this.sessionId) return [];

    try {
      return await invoke<CollaborationEvent[]>('get_collaboration_events', {
        sessionId: this.sessionId,
        since: timestamp,
      });
    } catch (error) {
      console.error('Failed to get events:', error);
      return [];
    }
  }

  /**
   * Add event handler
   */
  onEvent(handler: CollaborationEventHandler): () => void {
    this.eventHandlers.push(handler);
    return () => {
      const index = this.eventHandlers.indexOf(handler);
      if (index > -1) {
        this.eventHandlers.splice(index, 1);
      }
    };
  }

  /**
   * Add presence update handler
   */
  onPresenceUpdate(handler: PresenceUpdateHandler): () => void {
    this.presenceHandlers.push(handler);
    return () => {
      const index = this.presenceHandlers.indexOf(handler);
      if (index > -1) {
        this.presenceHandlers.splice(index, 1);
      }
    };
  }

  /**
   * Add conflict handler
   */
  onConflict(handler: ConflictHandler): () => void {
    this.conflictHandlers.push(handler);
    return () => {
      const index = this.conflictHandlers.indexOf(handler);
      if (index > -1) {
        this.conflictHandlers.splice(index, 1);
      }
    };
  }

  /**
   * Check if connected to collaboration session
   */
  isSessionActive(): boolean {
    return this.isConnected && !!this.sessionId;
  }

  /**
   * Get current session info
   */
  getSessionInfo(): { sessionId?: string; userId: string; userName: string; workbookId: string } {
    return {
      sessionId: this.sessionId,
      userId: this.userId,
      userName: this.userName,
      workbookId: this.workbookId,
    };
  }

  /**
   * Set up event listeners for real-time updates
   */
  private async setupEventListeners(): Promise<void> {
    // Listen for collaboration events
    this.eventUnlisten = await listen<CollaborationEvent>('collaboration-event', (event) => {
      // Don't process our own events
      if (event.payload.user_id !== this.userId) {
        this.eventHandlers.forEach(handler => handler(event.payload));
      }
    });

    // Listen for presence updates
    this.presenceUnlisten = await listen<UserPresence>('presence-update', (event) => {
      // Don't process our own presence updates
      if (event.payload.user_id !== this.userId) {
        this.presenceHandlers.forEach(handler => handler(event.payload));
      }
    });

    // Listen for conflicts
    await listen('collaboration-conflict', (event) => {
      this.conflictHandlers.forEach(handler => handler(event.payload));
    });
  }

  /**
   * Start heartbeat to maintain connection
   */
  private startHeartbeat(): void {
    this.heartbeatInterval = window.setInterval(async () => {
      try {
        await this.updatePresence();
      } catch (error) {
        console.error('Heartbeat failed:', error);
        // Attempt to reconnect
        if (this.isConnected) {
          this.handleDisconnection();
        }
      }
    }, 30000); // 30 seconds
  }

  /**
   * Handle disconnection
   */
  private handleDisconnection(): void {
    console.log('Collaboration session disconnected, attempting to reconnect...');
    this.isConnected = false;
    
    // Attempt to reconnect after a delay
    setTimeout(async () => {
      try {
        await this.startSession();
        console.log('Collaboration session reconnected');
      } catch (error) {
        console.error('Failed to reconnect:', error);
      }
    }, 5000);
  }

  /**
   * Clean up resources
   */
  private cleanup(): void {
    if (this.heartbeatInterval) {
      clearInterval(this.heartbeatInterval);
      this.heartbeatInterval = undefined;
    }

    if (this.eventUnlisten) {
      this.eventUnlisten();
      this.eventUnlisten = undefined;
    }

    if (this.presenceUnlisten) {
      this.presenceUnlisten();
      this.presenceUnlisten = undefined;
    }

    this.sessionId = undefined;
  }

  /**
   * Create operation for cell edit
   */
  static createCellEditOperation(
    sheetId: string,
    row: number,
    col: number,
    oldValue: string,
    newValue: string,
    formula?: string
  ): CollaborationOperation {
    return {
      CellEdit: {
        sheet_id: sheetId,
        row,
        col,
        old_value: oldValue,
        new_value: newValue,
        formula,
      },
    };
  }

  /**
   * Create operation for range edit
   */
  static createRangeEditOperation(
    sheetId: string,
    startRow: number,
    startCol: number,
    endRow: number,
    endCol: number,
    operations: CellOperation[]
  ): CollaborationOperation {
    return {
      RangeEdit: {
        sheet_id: sheetId,
        start_row: startRow,
        start_col: startCol,
        end_row: endRow,
        end_col: endCol,
        operations,
      },
    };
  }

  /**
   * Create operation for sheet creation
   */
  static createSheetCreateOperation(sheetId: string, sheetName: string): CollaborationOperation {
    return {
      SheetCreate: {
        sheet_id: sheetId,
        sheet_name: sheetName,
      },
    };
  }

  /**
   * Create operation for sheet deletion
   */
  static createSheetDeleteOperation(sheetId: string): CollaborationOperation {
    return {
      SheetDelete: {
        sheet_id: sheetId,
      },
    };
  }

  /**
   * Create operation for sheet rename
   */
  static createSheetRenameOperation(
    sheetId: string,
    oldName: string,
    newName: string
  ): CollaborationOperation {
    return {
      SheetRename: {
        sheet_id: sheetId,
        old_name: oldName,
        new_name: newName,
      },
    };
  }

  /**
   * Create operation for format change
   */
  static createFormatChangeOperation(
    sheetId: string,
    row: number,
    col: number,
    formatType: string,
    formatValue: string
  ): CollaborationOperation {
    return {
      FormatChange: {
        sheet_id: sheetId,
        row,
        col,
        format_type: formatType,
        format_value: formatValue,
      },
    };
  }
}

export default CollaborationManager;
