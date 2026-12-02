import { useCallback, useEffect, useRef, useState } from 'react';
import { PeerSwarm, type SwarmMessage } from '../swarm/PeerSwarm';
import { decideP2p } from '../wasm';
import type { TrackPoint } from './useGeolocation';

export interface PeerSwarmState {
  peers: number;
  cell: string | null;
  precision: number | null;
  mode: 'direct' | 'server';
  broadcast: (message: SwarmMessage) => void;
}

interface ConnectionLike {
  effectiveType?: string;
  type?: string;
  saveData?: boolean;
  roam?: boolean;
}

function networkClass(): string {
  const connection = (navigator as Navigator & { connection?: ConnectionLike }).connection;
  if (connection === undefined) {
    return 'unknown';
  }
  if (connection.type === 'wifi') {
    return 'wifi';
  }
  switch (connection.effectiveType) {
    case '5g':
      return '5g';
    case '4g':
      return '4g';
    case '3g':
      return '3g';
    case '2g':
    case 'slow-2g':
      return '2g';
    default:
      return 'unknown';
  }
}

/** Joins the geohash swarm around the latest fix while tracking. */
export function usePeerSwarm(
  latest: TrackPoint | null,
  tracking: boolean,
  online: boolean,
  peerId: string,
  onMessage: (message: SwarmMessage) => void,
): PeerSwarmState {
  const [peers, setPeers] = useState(0);
  const [cell, setCell] = useState<string | null>(null);
  const [precision, setPrecision] = useState<number | null>(null);
  const [mode, setMode] = useState<'direct' | 'server'>('server');
  const swarmRef = useRef<PeerSwarm | null>(null);
  const messageRef = useRef(onMessage);
  messageRef.current = onMessage;

  const lat = latest === null ? null : Math.round(latest.lat * 1000) / 1000;
  const lon = latest === null ? null : Math.round(latest.lon * 1000) / 1000;

  useEffect(() => {
    if (!tracking || !online || lat === null || lon === null) {
      swarmRef.current?.stop();
      swarmRef.current = null;
      setPeers(0);
      setCell(null);
      setPrecision(null);
      setMode('server');
      return;
    }
    let swarm: PeerSwarm | null = null;
    let active = true;
    const connection = (navigator as Navigator & { connection?: ConnectionLike }).connection;
    void decideP2p(
      true,
      networkClass(),
      connection?.saveData === true,
      connection?.roam === true,
    ).then((decision) => {
      if (!active || decision !== 'direct') {
        setMode('server');
        return;
      }
      setMode('direct');
      swarm = new PeerSwarm({
        lat,
        lon,
        peerId,
        onMessage: (message) => messageRef.current(message),
        onPeers: (ids) => setPeers(ids.length),
        onCell: (hash, value) => {
          setCell(hash);
          setPrecision(value);
        },
      });
      swarmRef.current = swarm;
      swarm.start();
    });
    return () => {
      active = false;
      swarm?.stop();
      if (swarmRef.current === swarm) {
        swarmRef.current = null;
      }
      setPeers(0);
      setCell(null);
      setPrecision(null);
      setMode('server');
    };
  }, [tracking, online, lat, lon, peerId]);

  const broadcast = useCallback((message: SwarmMessage) => {
    swarmRef.current?.broadcast(message);
  }, []);

  return { peers, cell, precision, mode, broadcast };
}
