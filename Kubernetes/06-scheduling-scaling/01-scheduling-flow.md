---
title: Scheduling flow
section: 06-scheduling-scaling
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, scheduling, placement]
status: draft
---

# Scheduling flow

## 1. Summary

The scheduler picks a node for each new pod. It works in two phases: filtering and scoring. The kubelet then starts the pod on the chosen node.

## 2. Why it matters

Placement decides latency, cost, and failure domains. A pod on the wrong zone costs network time or breaks a volume mount. When a pod stays `Pending`, the event text names the filter that failed; that text is the fastest path to the cause.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Queue** | The list of pods that wait for a node. |
| **Filter** | A check that removes a node that cannot run the pod. |
| **Score** | A value from 0 to 100 for a node that passed the filters. |
| **Binding** | The write that sets `spec.nodeName`. |
| **Preemption** | The eviction of lower-priority pods. |
| **Profile** | A named scheduler configuration. |
| **Inter-pod affinity** | A rule about other pods on the node. |

## 4. How it works

A new pod enters the active queue. A scheduling cycle takes one pod from the queue.

In the `PreFilter` stage, plugins prepare data, for example the sum of the pod requests. In `Filter`, each plugin checks each node.

The remaining nodes enter `Score`. Each plugin returns a value, and the weights produce a total.

The scheduler picks the node with the highest score. A tie is broken at random.

The `Reserve` stage marks the resources, then `Permit` runs, and finally `Bind` writes the binding. The kubelet on that node then starts the pod.

If no node passes, the pod goes back to the queue and the scheduler emits a `FailedScheduling` event.

> **NOTE:** `spec.nodeName` set directly skips the scheduler. The kubelet starts the pod, but resource fit is not checked.

## 5. Diagrams

```mermaid
flowchart TD
  Q[Active queue] --> PF[PreFilter]
  PF --> F[Filter]
  F --> S[Score]
  S --> R[Reserve and Bind]
  R --> K[Kubelet starts pod]
  F -->|No node| E[FailedScheduling]
```

The diagram shows one scheduling cycle from the queue to the binding.

```mermaid
sequenceDiagram
  participant W as Watch
  participant S as Scheduler
  participant N as Node
  participant K as Kubelet
  W->>S: Pod without node
  S->>S: Filter and score
  S->>N: Bind pod
  N->>K: Assignment
  K->>K: Start containers
```

The sequence shows the order from the watch event to the container start.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: spread
spec:
  topologySpreadConstraints:
    - maxSkew: 1                     # Allowed difference between zones
      topologyKey: topology.kubernetes.io/zone
      whenUnsatisfiable: ScheduleAnyway   # Soft rule
      labelSelector:
        matchLabels:
          app: web
  affinity:
    nodeAffinity:
      preferredDuringSchedulingIgnoredDuringExecution:   # Soft preference
        - weight: 80
          preference:
            matchExpressions:
              - key: node-type
                operator: In
                values: ["general"]
  containers:
    - name: app
      image: nginx:1.27
      resources:
        requests:
          cpu: 200m
          memory: 128Mi
```

## 7. Procedure

1. Do this: create the pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
2. Do this: check the node assignment.
   ```bash
   kubectl get pod spread -o wide
   ```
3. Do this: read the event that the scheduler wrote.
   ```bash
   kubectl get events --field-selector involvedObject.name=spread
   ```
   Expected output: `Scheduled` with the node name.
4. Do this: check the node score behavior with a forced constraint.
   ```bash
   kubectl patch pod spread -p '{"spec":{"nodeSelector":{"disk":"nvme"}}}' --dry-run=server
   ```
5. Do this: read the scheduler log for the pod.
   ```bash
   kubectl logs -n kube-system -l component=kube-scheduler --tail=50 | grep spread
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `0/3 nodes are available` | Every node failed one filter | Read the event; it names the filter. |
| Pod spread is uneven | Soft constraint is ignored | Use `DoNotSchedule` for a hard rule. |
| Pod lands on one node | No spread constraint and no affinity | Add a spread constraint. |
| Pod skips the scheduler | `nodeName` was set | Remove `nodeName` and use a selector. |
| Long queue delay | Many pods or slow plugins | Check scheduler latency metrics. |

## 9. Best practices

1. Read `FailedScheduling` events before you change the spec.
2. Use soft rules for preferences and hard rules for requirements.
3. Add spread constraints for multi-zone clusters.
4. Keep the number of scheduler plugins small.
5. Do not set `nodeName` directly.

## 10. Related topics

- [Affinity, taints, tolerations](02-affinity-taints-tolerations.md)
- [Topology and priority](03-topology-priority.md)
- [Scheduler](../01-architecture/04-scheduler.md)
- [HPA, VPA, Cluster Autoscaler](04-hpa-vpa-cluster-autoscaler.md)

## 11. Check yourself

1. Which phase removes nodes?
2. What value does a score plugin return?
3. What does the `Bind` stage write?
4. What happens when no node passes?
5. Why does `nodeName` bypass the scheduler?

<details>
<summary>Answers</summary>

1. The `Filter` phase.
2. A value from 0 to 100.
3. The binding, which sets `spec.nodeName`.
4. The pod stays `Pending` with a `FailedScheduling` event.
5. The pod already has a node, so no decision is needed.

</details>

## 12. Quick reference

```bash
kubectl get pod p -o wide                        # Node
kubectl get events --field-selector reason=FailedScheduling
kubectl describe pod p | grep -A4 Events
kubectl logs -n kube-system -l component=kube-scheduler
kubectl describe node n | grep -A5 "Allocated resources"
```

| Stage | Purpose |
|-------|---------|
| `PreFilter` | Prepare per-pod data |
| `Filter` | Remove impossible nodes |
| `Score` | Rank nodes |
| `Reserve` | Hold resources |
| `Bind` | Write the assignment |
