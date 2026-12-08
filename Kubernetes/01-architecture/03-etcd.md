---
title: etcd
section: 01-architecture
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, architecture, etcd, storage]
status: draft
---

# etcd

## 1. Summary

`etcd` is a distributed key-value store. It holds the complete state of the cluster. The API server is the only Kubernetes component that reads and writes it. If you lose `etcd` without a backup, you lose the cluster.

## 2. Why it matters

`etcd` is the source of truth for every object. Slow writes make every API call slow. A lost quorum stops all changes. Disk latency and database size are the two limits that most often hurt a cluster. A tested backup is the only recovery path.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Member** | One `etcd` process in the cluster. |
| **Quorum** | The majority of members that must agree on a write. |
| **Leader** | The member that handles writes. |
| **Raft** | The consensus protocol that `etcd` uses. |
| **Revision** | The global counter for all changes. |
| **Compaction** | The removal of old revisions to save space. |
| **Defragmentation** | The rebuild of the database file to free space. |

## 4. How it works

A write goes to the leader. The leader copies the entry to the followers. When a quorum acknowledges the entry, the leader commits it and replies.

A three-member cluster needs two members for a quorum. A five-member cluster needs three. Add members in odd numbers.

Every change gets a revision number. A watch request starts at a revision and receives all later events.

`etcd` keeps old revisions until compaction. Kubernetes runs compaction on a schedule. The database file does not shrink after compaction; you must defragment it.

> **WARNING:** Do not run more than one `etcd` member on the same disk. Disk contention causes leader changes and slow writes.

> **NOTE:** Managed clusters operate `etcd` for you. You cannot defragment or back it up directly.

## 5. Diagrams

```mermaid
flowchart TD
  API[API server] --> L[Leader]
  L --> F1[Follower 1]
  L --> F2[Follower 2]
  F1 --> D1[(Disk)]
  F2 --> D2[(Disk)]
  L --> D3[(Disk)]
```

The diagram shows that the leader copies every write to the followers.

```mermaid
sequenceDiagram
  participant A as API server
  participant L as Leader
  participant F as Followers
  A->>L: Put key
  L->>F: Append entry
  F-->>L: Ack
  L->>L: Commit
  L-->>A: Success
```

The sequence shows when a write is durable.

## 6. Example

A `kubeadm` stack runs `etcd` as a static pod:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: etcd-cp
  namespace: kube-system
spec:
  hostNetwork: true
  containers:
    - name: etcd
      image: registry.k8s.io/etcd:3.5.15-0
      command:
        - etcd
        - --data-dir=/var/lib/etcd        # Local disk path
        - --listen-client-urls=https://127.0.0.1:2379
        - --advertise-client-urls=https://10.0.0.10:2379
        - --initial-cluster=cp=https://10.0.0.10:2380   # Member list
```

## 7. Procedure

1. Do this: check the member list. Run this inside the `etcd` pod.
   ```bash
   kubectl exec -n kube-system etcd-cp -- \
     etcdctl --cacert /etc/kubernetes/pki/etcd/ca.crt \
     --cert /etc/kubernetes/pki/etcd/server.crt \
     --key /etc/kubernetes/pki/etcd/server.key \
     member list
   ```
   Expected output: one line for each member, with `started` in the last column.
2. Do this: check the endpoint health.
   ```bash
   kubectl exec -n kube-system etcd-cp -- etcdctl endpoint health --cluster
   ```
   Expected output:
   ```
   https://10.0.0.10:2379 is healthy: successfully committed proposal
   ```
3. Do this: back up the database (read-only).
   ```bash
   kubectl exec -n kube-system etcd-cp -- \
     etcdctl snapshot save /var/lib/etcd/snap.db
   ```
4. Do this: check the database size.
   ```bash
   kubectl exec -n kube-system etcd-cp -- \
     etcdctl endpoint status --cluster -w table
   ```
5. Do this: defragment one member. This is a maintenance action.
   ```bash
   kubectl exec -n kube-system etcd-cp -- etcdctl defrag
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `etcdserver: no leader` | Quorum is lost | Restore a member or a snapshot. |
| API writes take seconds | Slow disk or `fsync` latency | Move `etcd` to a local SSD. |
| `database space exceeded` | No compaction or defragmentation | Run compaction and defrag. |
| Frequent leader changes | Network delay or CPU pressure | Check network and CPU limits. |
| Member cannot join | Wrong peer URLs or certificates | Check the peer list and the certificates. |

## 9. Best practices

1. Use three or five members.
2. Use dedicated local SSD disks.
3. Back up with `etcdctl snapshot save` on a schedule.
4. Test the restore procedure on a spare cluster.
5. Alert when the database is larger than 4 GiB.

## 10. Related topics

- [API server](02-api-server.md)
- [Control plane](01-control-plane.md)
- [Backup and upgrade](../08-operations/04-backup-upgrade.md)

## 11. Check yourself

1. How many members does a three-member cluster need for a write?
2. Which protocol keeps the members in agreement?
3. What does compaction do?
4. What must you do after compaction to shrink the file?
5. Which component writes to `etcd`?

<details>
<summary>Answers</summary>

1. Two.
2. Raft.
3. It removes old revisions.
4. Defragment the member.
5. Only the API server.

</details>

## 12. Quick reference

```bash
etcdctl member list                     # Members
etcdctl endpoint health --cluster       # Health
etcdctl endpoint status -w table        # Size and leader
etcdctl snapshot save snap.db           # Backup
etcdctl snapshot restore snap.db        # Restore to a new data dir
etcdctl defrag                          # Rebuild the file
etcdctl compact <revision>              # Remove old revisions
```

| Default port | Use |
|--------------|-----|
| 2379 | Client traffic |
| 2380 | Peer traffic |
