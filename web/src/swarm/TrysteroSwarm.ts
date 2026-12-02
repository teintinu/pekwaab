/**
 * Serverless discovery through Trystero's BitTorrent strategy.
 *
 * Rooms are geohash cells. When a room reaches the split threshold the client leaves and joins a
 * child cell (precision + 1); when it is sparse for a while it merges back. The backend remains the
 * authoritative seed/fallback.
 */
import { encodeGeohash } from './geohash';
import type { SwarmMessage } from './PeerSwarm';

const APP_ID = 'pekwaab.com/swarm';
const SPLIT_AT = 16;
const MERGE_AT = 4;
const MAX_PRECISION = 7;
const MIN_PRECISION = 4;
const MERGE_DELAY_MS = 60_000;

export interface TrysteroOptions {
  lat: number;
  lon: number;
  peerId: string;
  onMessage?: (message: SwarmMessage) => void;
  onPeers?: (peers: string[]) => void;
  onCell?: (cell: string, precision: number) => void;
}

interface TrysteroRoom {
  makeAction: (name: string) => {
    send: (data: unknown) => Promise<void>;
    onMessage: (callback: (data: SwarmMessage) => void) => void;
  };
  getPeers: () => Record<string, unknown>;
  onPeerJoin: (callback: () => void) => void;
  onPeerLeave: (callback: () => void) => void;
  leave: () => Promise<void>;
}

export class TrysteroSwarm {
  private readonly options: TrysteroOptions;
  private room: TrysteroRoom | null = null;
  private action: { send: (data: unknown) => Promise<void> } | null = null;
  private precision = MIN_PRECISION;
  private closed = false;
  private mergeTimer: number | null = null;
  private readonly seen = new Set<string>();

  constructor(options: TrysteroOptions) {
    this.options = options;
  }

  async start(): Promise<void> {
    this.closed = false;
    await this.join(this.precision);
  }

  async stop(): Promise<void> {
    this.closed = true;
    if (this.mergeTimer !== null) {
      window.clearTimeout(this.mergeTimer);
    }
    const room = this.room;
    this.room = null;
    this.action = null;
    await room?.leave().catch(() => undefined);
  }

  async broadcast(message: SwarmMessage): Promise<void> {
    if (this.seen.has(message.id)) {
      return;
    }
    this.seen.add(message.id);
    await this.action?.send(message).catch(() => undefined);
  }

  private async join(precision: number): Promise<void> {
    if (this.closed) {
      return;
    }
    const roomId = encodeGeohash(this.options.lat, this.options.lon, precision);
    const module = await import('@trystero-p2p/torrent');
    if (this.closed) {
      return;
    }
    const room = module.joinRoom({ appId: APP_ID }, roomId) as unknown as TrysteroRoom;
    this.room = room;
    this.precision = precision;
    this.options.onCell?.(roomId, precision);
    const action = room.makeAction('pekwaab');
    this.action = action;
    action.onMessage((message) => {
      if (typeof message?.id !== 'string' || this.seen.has(message.id)) {
        return;
      }
      this.seen.add(message.id);
      this.options.onMessage?.(message);
    });
    const report = () => {
      const peers = Object.keys(room.getPeers());
      this.options.onPeers?.(peers);
      this.adapt(peers.length);
    };
    room.onPeerJoin(report);
    room.onPeerLeave(report);
    report();
  }

  private adapt(peers: number): void {
    if (peers >= SPLIT_AT && this.precision < MAX_PRECISION) {
      void this.rejoin(this.precision + 1);
      return;
    }
    if (peers <= MERGE_AT && this.precision > MIN_PRECISION && this.mergeTimer === null) {
      this.mergeTimer = window.setTimeout(() => {
        this.mergeTimer = null;
        if (!this.closed && this.room !== null) {
          const count = Object.keys(this.room.getPeers()).length;
          if (count <= MERGE_AT) {
            void this.rejoin(this.precision - 1);
          }
        }
      }, MERGE_DELAY_MS);
    }
  }

  private async rejoin(precision: number): Promise<void> {
    const room = this.room;
    this.room = null;
    this.action = null;
    await room?.leave().catch(() => undefined);
    await this.join(precision);
  }
}
