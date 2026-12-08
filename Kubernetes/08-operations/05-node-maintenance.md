---
title: Node maintenance
section: 08-operations
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, operations, nodes, maintenance]
status: draft
---

# Node maintenance

## 1. Summary

Node maintenance removes a node from service without a user impact. Cordon stops new pods. Drain moves the running pods. Then you repair, patch, or upgrade the node and return it.

## 2. Why it matters

A node needs kernel patches, disk repairs, and upgrades. A sudden stop loses pods and can corrupt local data. A planned drain moves the workload and respects the disruption budgets.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Cordon** | A mark that blocks new pods on a node. |
| **Drain** | The eviction of pods from a node. |
| **`PodDisruptionBudget`** | A limit on voluntary evictions. |
| **Eviction** | The removal of a pod from a node. |
| **`emptyDir` data** | Temporary data that a drain deletes. |
| **Graceful shutdown** | A stop that lets pods finish their work. |
| **Node lease** | The heartbeat object for a node. |

## 4. How it works

`kubectl cordon` sets the taint `node.kubernetes.io/unschedulable`. The scheduler then skips the node.

`kubectl drain` cordons the node and evicts its pods. DaemonSet pods stay unless you add `--ignore-daemonsets`. Pods that use `emptyDir` need `--delete-emptydir-data`.

The eviction API respects `PodDisruptionBudget` objects. A drain waits when a budget would be exceeded.

A pod that a controller owns gets a replacement on another node. A bare pod is not replaced, so the drain blocks until you delete it or add `--force`.

After the repair, `kubectl uncordon` removes the taint and the node accepts pods again.

> **WARNING:** `--force` can delete a pod that a controller does not own. Check the pod first.

> **NOTE:** Cordon and drain do not stop the kubelet or the runtime. Stop those services only after the node is empty.

## 5. Diagrams

```mermaid
flowchart TD
  C[Cordon] --> D[Drain]
  D --> R[Repair node]
  R --> U[Uncordon]
  U --> P[Pods return]
  D --> B{PDB allows?}
  B -->|No| W[Wait]
```

The diagram shows the maintenance cycle and the budget check.

```mermaid
sequenceDiagram
  participant O as Operator
  participant A as API server
  participant P as Pods
  participant C as Controller
  O->>A: Cordon node
  O->>A: Evict pods
  A->>P: Terminate with grace
  C->>A: Create replacement
  O->>A: Uncordon node
```

The sequence shows a drain and the replacement of the pods.

## 6. Example

A `PodDisruptionBudget` that allows one pod to go down:

```yaml
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: web-pdb
spec:
  minAvailable: 2             # Keep two pods ready
  selector:
    matchLabels:
      app: web                # Applies to these pods
```

With three replicas, a drain evicts one pod at a time.

## 7. Procedure

1. Do this: check the pods on the node.
   ```bash
   kubectl get pods -A --field-selector spec.nodeName=worker-1
   ```
2. Do this: stop new pods on the node (changes the cluster).
   ```bash
   kubectl cordon worker-1
   ```
   Expected output:
   ```
   node/worker-1 cordoned
   ```
3. Do this: move the pods (changes the cluster).
   ```bash
   kubectl drain worker-1 --ignore-daemonsets --delete-emptydir-data --timeout=300s
   ```
   Expected output: one `evicting pod` line for each pod, then `node/worker-1 drained`.
4. Do this: repair or upgrade the node.
   ```bash
   apt-get update && apt-get install -y kubelet=1.31.0-1.1 kubeadm=1.31.0-1.1
   systemctl restart kubelet
   ```
5. Do this: check that the node is healthy.
   ```bash
   kubectl get node worker-1
   ```
   Expected output: `STATUS` is `Ready` with `SchedulingDisabled`.
6. Do this: return the node to service (changes the cluster).
   ```bash
   kubectl uncordon worker-1
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Drain is blocked | A pod has no controller | Delete the pod or use `--force`. |
| Drain waits forever | A `PodDisruptionBudget` blocks it | Check the budget and the ready pods. |
| Pods do not return | The node is still cordoned | Run `kubectl uncordon`. |
| Node stays `NotReady` | The kubelet is down | Check the kubelet log. |
| Data is lost | The pod used `emptyDir` | Move the data to a claim. |

## 9. Best practices

1. Add a `PodDisruptionBudget` to every critical service.
2. Drain one node at a time.
3. Check pod placement before and after the drain.
4. Move important data off `emptyDir`.
5. Keep one spare node for maintenance.

## 10. Related topics

- [Topology and priority](../06-scheduling-scaling/03-topology-priority.md)
- [Backup and upgrade](04-backup-upgrade.md)
- [Worker node components](../01-architecture/06-worker-node-components.md)
- [Volumes](../05-storage/01-volumes.md)

## 11. Check yourself

1. Which command stops new pods on a node?
2. Which command moves the existing pods?
3. Which object limits voluntary evictions?
4. Which flag is needed for DaemonSet pods?
5. What removes the unschedulable taint?

<details>
<summary>Answers</summary>

1. `kubectl cordon`.
2. `kubectl drain`.
3. `PodDisruptionBudget`.
4. `--ignore-daemonsets`.
5. `kubectl uncordon`.

</details>

## 12. Quick reference

```bash
kubectl cordon node                       # Block new pods
kubectl drain node --ignore-daemonsets --delete-emptydir-data
kubectl uncordon node                     # Allow pods
kubectl get pods -A --field-selector spec.nodeName=node
kubectl get pdb -A                        # Disruption budgets
systemctl status kubelet                  # On the node
```

| Command | Effect |
|---------|--------|
| `cordon` | Sets `unschedulable` |
| `drain` | Cordon plus evict |
| `uncordon` | Clears `unschedulable` |
