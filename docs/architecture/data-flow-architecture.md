# Data flow architecture

## Discovery and pairing

```mermaid
sequenceDiagram
 participant U as User
 participant A as App/Engine A
 participant D as Discovery adapter
 participant B as Peer B
 A->>D: browse local service
 D-->>A: unauthenticated endpoint candidate
 A-->>U: show untrusted candidate / QR option
 U->>A: select and start pairing
 A->>B: bounded protocol hello + ephemeral pairing proof
 B-->>A: authenticated exchange and verification data
 A-->>U: show peer identity comparison
 U->>A: approve
 A->>A: persist trust after verified exchange
 A->>B: pairing completion
```

The exchange follows [identity-and-pairing.md](../connectivity/identity-and-pairing.md); the diagram is semantic, not cryptographic wire order. Independent review remains required before implementation. No trust record exists before proof and both local approvals.

## Session, feature request, transfer and recovery

Each new connection begins with protocol version negotiation, trusted identity authentication, freshness/replay protection and capability negotiation. Authorization is checked per feature command. File transfer begins with metadata and explicit receive authorization/destination, then bounded chunk streaming, integrity verification and atomic completion. Progress is persisted at safe checkpoints. Disconnect pauses or fails according to resumability; on reconnect both sides reconcile transfer ID, content identity, offset and digest state before resuming. Never trust peer-reported completion without local verification.

```mermaid
sequenceDiagram
 participant A as Initiator engine
 participant B as Peer engine
 participant SA as Session/auth service
 participant T as Transfer service
 participant FS as Destination adapter
 A->>B: establish transport and protocol hello
 B-->>A: authenticate identity + negotiate version/capabilities
 SA-->>A: verified trusted session
 A->>B: authorized transfer request + metadata
 B-->>A: user approval / destination grant
 loop bounded chunks
 A->>B: chunk(offset, bytes, integrity context)
 B->>FS: write to partial file
 B-->>A: acknowledged durable checkpoint/progress
 end
 B->>FS: verify digest, finalize atomically
 B-->>A: verified completion
```

## Revocation and disconnect

Local revocation closes matching active sessions, removes authorization and records revocation. Remote offline devices are denied when they reconnect because local trust is absent. Disconnect cancels child operations or pauses only those explicitly resumable; resources are closed in `finally`-equivalent cleanup. Feature data flows are permission-scoped; no feature may read another feature's content without an explicit contract.

## Related

[Pairing](../connectivity/identity-and-pairing.md), [session](../connectivity/session-management.md), [transfer](../connectivity/file-transfer.md).
