import type { WsEvent } from './types';
import { isTauri, setupTauriEvents } from './tauri';
import { createWsEventsTicket, getWsBase } from './client';

type EventHandler = (event: WsEvent) => void;

export class OneBrainWs {
  private ws: WebSocket | null = null;
  private handlers: Map<string, Set<EventHandler>> = new Map();
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private reconnectDelay = 2000;
  private tauriCleanup: (() => void) | null = null;
  private connecting = false;

  connect(token: string) {
    // Tauri desktop mode: use native IPC events instead of WebSocket
    if (isTauri()) {
      if (this.tauriCleanup) return; // already connected
      setupTauriEvents((event) => {
        const wsEvent: WsEvent = event as WsEvent;
        this.emit(wsEvent.event_type, wsEvent);
        this.emit('*', wsEvent);
      }).then((cleanup) => {
        this.tauriCleanup = cleanup;
      });
      return;
    }

    // Browser mode: WebSocket. The API token stays in the Authorization header
    // of a ticket request; the WebSocket URL carries only a single-use ticket.
    if (this.ws?.readyState === WebSocket.OPEN || this.connecting) return;
    if (!token) return; // no token configured yet (AuthGate/Settings)
    this.connecting = true;
    createWsEventsTicket(token)
      .then((ticket) => {
        this.connecting = false;
        this.open(ticket, token);
      })
      .catch(() => {
        this.connecting = false;
        this.scheduleReconnect(token);
      });
  }

  private open(ticket: string, token: string) {
    try {
      this.ws = new WebSocket(`${getWsBase()}/ws/events?ticket=${encodeURIComponent(ticket)}`);
      this.ws.onmessage = (e) => {
        try {
          const event: WsEvent = JSON.parse(e.data);
          this.emit(event.event_type, event);
          this.emit('*', event); // wildcard listeners
        } catch { /* ignore parse errors */ }
      };
      this.ws.onclose = () => {
        this.scheduleReconnect(token);
      };
      this.ws.onerror = () => {
        this.ws?.close();
      };
    } catch { /* ignore connection errors */ }
  }

  disconnect() {
    if (this.tauriCleanup) {
      this.tauriCleanup();
      this.tauriCleanup = null;
    }
    if (this.reconnectTimer) clearTimeout(this.reconnectTimer);
    this.ws?.close();
    this.ws = null;
  }

  on(eventType: string, handler: EventHandler) {
    if (!this.handlers.has(eventType)) {
      this.handlers.set(eventType, new Set());
    }
    this.handlers.get(eventType)!.add(handler);
    return () => { this.handlers.get(eventType)?.delete(handler); };
  }

  private emit(eventType: string, event: WsEvent) {
    this.handlers.get(eventType)?.forEach(h => h(event));
  }

  private scheduleReconnect(token: string) {
    if (this.reconnectTimer) return;
    this.reconnectTimer = setTimeout(() => {
      this.reconnectTimer = null;
      this.connect(token);
    }, this.reconnectDelay);
  }
}

export const ws = new OneBrainWs();
