---
title: Scheduler
section: 01-architecture
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, architecture, scheduling]
status: draft
---

# Scheduler

## 1. Summary

The scheduler (`kube-scheduler`) assigns each new pod to a node. It watches for pods without a node, filters the nodes, scores them, and writes a binding. It never starts a container.

## 2. Why it matters

Scheduling decides performance, cost, and availability. A wrong request value leaves a pod `Pending`. A missing toleration sends a pod to the wrong node. Understanding the two phases explains most placement problems.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Filtering** | The phase that removes nodes that cannot run the pod. |
| **Scoring** | The phase that ranks the remaining nodes. |
| **Binding** | The object that sets `spec.nodeName` on a pod. |
| **Priority class** | A value that lets the scheduler preempt lower pods. |
| **Preemption** | The eviction of lower-priority pods to make room. |
| **Scheduling profile** | A named set of scheduler plugins. |
| **Pod disruption budget** | A rule that limits voluntary evictions. |

## 4. How it works

The scheduler watches the API server for pods with an empty `spec.nodeName`. It adds the pod to an internal queue.

In the filtering phase, each filter plugin checks every node. A node passes only if every filter passes. Examples are resource fit, taints, affinity, and volume topology.

In the scoring phase, each score plugin gives the remaining nodes a value from 0 to 100. The weights combine the scores.

The scheduler selects the highest score and writes a binding object. The kubelet on that node sees the pod and starts the containers.

If no node passes, the pod stays `Pending`. The scheduler emits a `FailedScheduling` event with the reason.

If the pod has a priority class, the scheduler can preempt lower-priority pods on a node.

> **NOTE:** The scheduler is pluggable. Version 1.31 uses the scheduling framework with stages such as `PreFilter`, `Filter`, `Score`, and `Bind`.

## 5. Diagrams

```mermaid
flowchart TD
  Q[Pending pod] --> F[Filter nodes]
  F --> S[Score nodes]
  S --> B[Bind to node]
  B --> K[Kubelet starts pod]
  F --> P[No node fits]
  P --> EV[FailedScheduling event]
```

The diagram shows the two phases and the failure path.

```mermaid
sequenceDiagram
  participant API as API server
  participant S as Scheduler
  participant N as Node
  API->>S: Pod without node
  S->>S: Filter and score
  S->>API: Bind pod
  API->>N: Assign pod
  N->>API: Pod Running
```

The sequence shows that the scheduler writes a binding and the node does the rest.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: pinned
spec:
  nodeSelector:
    disktype: ssd            # Only nodes with this label pass the filter
  tolerations:
    - key: dedicated          # Accept the taint on the node
      operator: Equal
      value: batch
      effect: NoSchedule
  containers:
    - name: app
      image: nginx:1.27
      resources:
        requests:
          cpu: 500m           # Must fit on the node
          memory: 256Mi
```

## 7. Procedure

1. Do this: find the scheduler pods.
   ```bash
   kubectl get pods -n kube-system -l component=kube-scheduler
   ```
2. Do this: create a pod that requests too much CPU (changes the cluster).
   ```bash
   kubectl run big --image=nginx:1.27 --overrides='{"spec":{"containers":[{"name":"big","image":"nginx:1.27","resources":{"requests":{"cpu":"64"}}}]}}'
   ```
3. Do this: read the scheduling event.
   ```bash
   kubectl describe pod big | tail -5
   ```
   Expected output:
   ```
   Warning  FailedScheduling  0/3 nodes are available: 3 Insufficient cpu.
   ```
4. Do this: show the scheduler decisions in the log.
   ```bash
   kubectl logs -n kube-system -l component=kube-scheduler --tail=30
   ```
5. Do this: delete the test pod (changes the cluster).
   ```bash
   kubectl delete pod big
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Insufficient cpu` | Requests are larger than free capacity | Lower the request or add a node. |
| `node(s) had untolerated taint` | Missing toleration | Add the toleration or remove the taint. |
| `node(s) didn't match Pod's node affinity` | Affinity is too strict | Relax the selector. |
| `pod has unbound immediate PersistentVolumeClaims` | No volume is available | Check the `StorageClass` and the claim. |
| Pod is `Pending` with no event | Scheduler is down | Check the scheduler log and lease. |

## 9. Best practices

1. Set accurate resource requests.
2. Prefer affinity over `nodeSelector` for flexible rules.
3. Use priority classes only for real criticality.
4. Pair preemption with `PodDisruptionBudget` objects.
5. Watch for `FailedScheduling` events in alerts.

## 10. Related topics

- [Scheduling flow](../06-scheduling-scaling/01-scheduling-flow.md)
- [Affinity, taints, tolerations](../06-scheduling-scaling/02-affinity-taints-tolerations.md)
- [Topology and priority](../06-scheduling-scaling/03-topology-priority.md)
- [Control plane](01-control-plane.md)

## 11. Check yourself

1. Which phase removes nodes?
2. What object does the scheduler write?
3. Who starts the container?
4. What happens if no node passes the filters?
5. What does preemption do?

<details>
<summary>Answers</summary>

1. The filtering phase.
2. A binding object that sets `spec.nodeName`.
3. The kubelet.
4. The pod stays `Pending` and gets a `FailedScheduling` event.
5. It evicts lower-priority pods to free space for a high-priority pod.

</details>

## 12. Quick reference

```bash
kubectl get pod p -o wide               # Node column
kubectl describe pod p | grep -A3 Events
kubectl describe node n | grep -A5 "Allocated resources"
kubectl logs -n kube-system -l component=kube-scheduler
kubectl get events --field-selector reason=FailedScheduling
```

| Field | Effect |
|-------|--------|
| `nodeSelector` | Hard label match |
| `affinity.nodeAffinity` | Hard or soft label match |
| `tolerations` | Accept a taint |
| `priorityClassName` | Order for preemption |
| `topologySpreadConstraints` | Balance across zones |
