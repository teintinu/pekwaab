import { useCallback, useEffect, useRef, useState } from 'react';
import { PeerSwarm, type SwarmMessage } from '../swarm/PeerSwarm';
import type { TrackPoint } from './useGeolocation';

export interface PeerSwarmState {
  peers: number;
  cell: string | null;
  precision: number | null;
  broadcast: (message: SwarmMessage) => void;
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
      return;
    }
    const swarm = new PeerSwarm({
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
    return () => {
      swarm.stop();
      if (swarmRef.current === swarm) {
        swarmRef.current = null;
      }
      setPeers(0);
      setCell(null);
      setPrecision(null);
    };
  }, [tracking, online, lat, lon, peerId]);

  const broadcast = useCallback((message: SwarmMessage) => {
    swarmRef.current?.broadcast(message);
  }, []);

  return { peers, cell, precision, broadcast };
}
