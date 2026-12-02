/**
 * WebRTC peer swarm for hazards and traffic.
 *
 * The server is only a rendezvous: it assigns a geohash cell and relays SDP/ICE. Application data
 * travels over DataChannels between vehicles. See docs/adr/0002-p2p-swarm.md.
 */

export type SwarmMessage = {
  id: string;
  kind: 'hazard' | 'traffic';
  payload: unknown;
  ttlMs: number;
};

type SignalPayload = { description?: RTCSessionDescriptionInit; candidate?: RTCIceCandidateInit };

const MAX_PEERS = 6;
const ICE_SERVERS: RTCIceServer[] = [{ urls: 'stun:stun.l.google.com:19302' }];

export interface PeerSwarmOptions {
  lat: number;
  lon: number;
  peerId: string;
  onMessage?: (message: SwarmMessage) => void;
  onPeers?: (peers: string[]) => void;
  onCell?: (cell: string, precision: number) => void;
}

function swarmUrl(): string {
  const configured = import.meta.env.VITE_SWARM_URL as string | undefined;
  if (configured !== undefined && configured.length > 0) {
    return configured;
  }
  const scheme = window.location.protocol === 'https:' ? 'wss' : 'ws';
  return `${scheme}://${window.location.host}/swarm/ws`;
}

export class PeerSwarm {
  private readonly options: PeerSwarmOptions;
  private socket: WebSocket | null = null;
  private readonly peers = new Map<string, RTCPeerConnection>();
  private readonly channels = new Map<string, RTCDataChannel>();
  private readonly seen = new Set<string>();
  private closed = false;
  private retry = 0;
  private retryTimer: number | null = null;

  constructor(options: PeerSwarmOptions) {
    this.options = options;
  }

  start(): void {
    this.closed = false;
    this.connect();
  }

  stop(): void {
    this.closed = true;
    if (this.retryTimer !== null) {
      window.clearTimeout(this.retryTimer);
    }
    this.socket?.close();
    for (const connection of this.peers.values()) {
      connection.close();
    }
    this.peers.clear();
    this.channels.clear();
    this.seen.clear();
  }

  broadcast(message: SwarmMessage): void {
    const text = JSON.stringify(message);
    for (const channel of this.channels.values()) {
      if (channel.readyState === 'open') {
        channel.send(text);
      }
    }
  }

  private connect(): void {
    if (this.closed) {
      return;
    }
    const url = new URL(swarmUrl());
    url.searchParams.set('lat', String(this.options.lat));
    url.searchParams.set('lon', String(this.options.lon));
    url.searchParams.set('peer_id', this.options.peerId);
    const socket = new WebSocket(url);
    this.socket = socket;
    socket.onopen = () => {
      this.retry = 0;
    };
    socket.onmessage = (event) =>
      this.handle(JSON.parse(String(event.data)) as Record<string, unknown>);
    socket.onclose = () => this.scheduleReconnect();
    socket.onerror = () => socket.close();
  }

  private scheduleReconnect(): void {
    if (this.closed) {
      return;
    }
    this.retry += 1;
    const delay = Math.min(30_000, 500 * 2 ** this.retry);
    this.retryTimer = window.setTimeout(() => this.connect(), delay);
  }

  private handle(message: Record<string, unknown>): void {
    const type = String(message.type ?? '');
    if (type === 'welcome' || type === 'cell') {
      this.options.onCell?.(String(message.cell), Number(message.precision));
      const peers = Array.isArray(message.peers) ? message.peers.map(String) : [];
      this.options.onPeers?.(peers);
      if (type === 'cell') {
        for (const id of [...this.peers.keys()]) {
          if (!peers.includes(id)) {
            this.closePeer(id);
          }
        }
      }
      for (const id of peers) {
        this.ensurePeer(id);
      }
      return;
    }
    if (type === 'peer_joined' || type === 'peer_left') {
      const id = String(message.peer_id);
      if (type === 'peer_joined') {
        this.ensurePeer(id);
      } else {
        this.closePeer(id);
      }
      return;
    }
    if (type === 'signal') {
      const from = String(message.from);
      void this.onSignal(from, message.payload as SignalPayload);
    }
  }

  private async onSignal(from: string, payload: SignalPayload): Promise<void> {
    const connection = this.ensurePeer(from);
    if (connection === null) {
      return;
    }
    if (payload.description !== undefined) {
      await connection.setRemoteDescription(payload.description);
      if (payload.description.type === 'offer') {
        const answer = await connection.createAnswer();
        await connection.setLocalDescription(answer);
        this.send(from, { description: connection.localDescription?.toJSON() });
      }
    } else if (payload.candidate !== undefined) {
      await connection.addIceCandidate(payload.candidate).catch(() => undefined);
    }
  }

  private ensurePeer(id: string): RTCPeerConnection | null {
    const existing = this.peers.get(id);
    if (existing !== undefined) {
      return existing;
    }
    if (this.peers.size >= MAX_PEERS) {
      return null;
    }
    const connection = new RTCPeerConnection({ iceServers: ICE_SERVERS });
    this.peers.set(id, connection);
    connection.onicecandidate = (event) => {
      if (event.candidate !== null) {
        this.send(id, { candidate: event.candidate.toJSON() });
      }
    };
    connection.onconnectionstatechange = () => {
      if (['failed', 'closed', 'disconnected'].includes(connection.connectionState)) {
        this.closePeer(id);
      }
    };
    connection.ondatachannel = (event) => this.attachChannel(id, event.channel);
    if (this.options.peerId < id) {
      const channel = connection.createDataChannel('pekwaab');
      this.attachChannel(id, channel);
      void connection
        .createOffer()
        .then((offer) => connection.setLocalDescription(offer))
        .then(() => this.send(id, { description: connection.localDescription?.toJSON() }));
    }
    return connection;
  }

  private attachChannel(id: string, channel: RTCDataChannel): void {
    this.channels.set(id, channel);
    channel.onmessage = (event) => this.receive(String(event.data));
  }

  private receive(text: string): void {
    try {
      const message = JSON.parse(text) as SwarmMessage;
      if (message.id === undefined || this.seen.has(message.id)) {
        return;
      }
      this.seen.add(message.id);
      this.options.onMessage?.(message);
    } catch {
      // A malformed peer message is ignored; the backend remains authoritative.
    }
  }

  private send(to: string, payload: SignalPayload): void {
    if (this.socket?.readyState !== WebSocket.OPEN) {
      return;
    }
    this.socket.send(JSON.stringify({ type: 'signal', to, payload }));
  }

  private closePeer(id: string): void {
    this.channels.get(id)?.close();
    this.channels.delete(id);
    this.peers.get(id)?.close();
    this.peers.delete(id);
  }
}
