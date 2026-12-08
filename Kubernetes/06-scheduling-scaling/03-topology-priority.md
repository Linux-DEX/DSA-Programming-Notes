---
title: Topology and priority
section: 06-scheduling-scaling
level: Advanced
k8s_version: 1.31
tags: [kubernetes, scheduling, topology, priority]
status: draft
---

# Topology and priority

## 1. Summary

Topology labels describe where a node is: region, zone, and host. Topology rules spread pods across those domains. Priority classes order pods when the cluster is full, and preemption makes room for critical pods.

## 2. Why it matters

One zone failure must not remove every replica. A spread constraint keeps the copies apart. Priority classes protect control plane and latency-critical pods from lower-priority batch work. Both are needed for real availability.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Topology key** | A node label that defines a domain, for example a zone. |
| **`maxSkew`** | The largest allowed difference between domains. |
| **`whenUnsatisfiable`** | `DoNotSchedule` or `ScheduleAnyway`. |
| **`minDomains`** | The minimum number of domains that must exist. |
| **`PriorityClass`** | A cluster-scoped object with a numeric value. |
| **Preemption** | The eviction of lower-priority pods for a pending pod. |
| **`PodDisruptionBudget`** | A limit on voluntary evictions. |

## 4. How it works

The scheduler reads the `topologySpreadConstraints` of a pod. It counts the matching pods in each domain of the topology key.

It places the pod in a domain that keeps the skew at or below `maxSkew`. With `DoNotSchedule`, a pod stays `Pending` when no domain can satisfy the rule.

Priority works in two ways. At scheduling time, a pod with a higher priority class goes ahead of lower ones in the queue. When no node fits, the scheduler can preempt lower-priority pods on one node.

A preempted pod is deleted, and its controller creates a replacement elsewhere. Preemption ignores `PodDisruptionBudget` objects, because it is not voluntary.

`system-cluster-critical` and `system-node-critical` are built-in classes with values above 2000000000.

> **WARNING:** Do not give application pods a system priority class. A high value can evict cluster components.

> **NOTE:** Two `PriorityClass` objects cannot have the same value. A pod without a class has priority 0.

## 5. Diagrams

```mermaid
flowchart TD
  P[Pending pod] --> TP[Count domain pods]
  TP --> SK{Skew under maxSkew?}
  SK -->|Yes| B[Bind to node]
  SK -->|No| E[Stay Pending]
  B --> PR{Priority higher?}
  PR -->|Yes| PM[Preempt lower pods]
```

The diagram shows the spread check and the priority interaction.

```mermaid
sequenceDiagram
  participant H as High pod
  participant S as Scheduler
  participant L as Low pod
  H->>S: No node fits
  S->>S: Find preemption target
  S->>L: Delete pod
  S->>H: Bind pod
```

The sequence shows how preemption frees capacity.

## 6. Example

```yaml
apiVersion: scheduling.k8s.io/v1
kind: PriorityClass
metadata:
  name: critical-api
value: 1000000                    # Higher than default workloads
globalDefault: false
description: "Payment API pods"
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: payments
spec:
  replicas: 3
  selector:
    matchLabels:
      app: payments
  template:
    metadata:
      labels:
        app: payments
    spec:
      priorityClassName: critical-api   # Uses the class above
      topologySpreadConstraints:
        - maxSkew: 1                    # Even zone spread
          topologyKey: topology.kubernetes.io/zone
          whenUnsatisfiable: DoNotSchedule   # Hard rule
          minDomains: 3                 # Need three zones
          labelSelector:
            matchLabels:
              app: payments
      containers:
        - name: api
          image: ghcr.io/example/payments:1.0
```

## 7. Procedure

1. Do this: create the class (changes the cluster).
   ```bash
   kubectl apply -f priorityclass.yaml
   ```
   Expected output:
   ```
   priorityclass.scheduling.k8s.io/critical-api created
   ```
2. Do this: check the node topology labels.
   ```bash
   kubectl get nodes -L topology.kubernetes.io/zone,topology.kubernetes.io/region
   ```
   Expected output: one zone value for each node.
3. Do this: deploy the workload (changes the cluster).
   ```bash
   kubectl apply -f deployment.yaml
   ```
4. Do this: check the spread across zones.
   ```bash
   kubectl get pods -l app=payments -o custom-columns=NAME:.metadata.name,NODE:.spec.nodeName
   ```
5. Do this: check the priority of a running pod.
   ```bash
   kubectl get pod -l app=payments -o jsonpath='{.items[0].spec.priority}'
   ```
   Expected output:
   ```
   1000000
   ```
6. Do this: list the priority classes.
   ```bash
   kubectl get priorityclass --sort-by=.value
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pods stay `Pending` with spread | `DoNotSchedule` and few domains | Use `ScheduleAnyway` or add nodes. |
| All replicas in one zone | No spread constraint | Add the constraint. |
| Critical pod is `Pending` | No lower-priority pod to preempt | Add capacity. |
| Pods are evicted at random | Same priority across workloads | Set distinct classes. |
| `minDomains` warning | Fewer domains than requested | Check the node zone labels. |

## 9. Best practices

1. Spread stateless workloads across at least three zones.
2. Use `DoNotSchedule` only when the domain count is stable.
3. Keep application priorities below the system classes.
4. Add a `PodDisruptionBudget` with every priority class.
5. Check zone labels after you add a node pool.

## 10. Related topics

- [Affinity, taints, tolerations](02-affinity-taints-tolerations.md)
- [Scheduling flow](01-scheduling-flow.md)
- [HPA, VPA, Cluster Autoscaler](04-hpa-vpa-cluster-autoscaler.md)
- [Node maintenance](../08-operations/05-node-maintenance.md)

## 11. Check yourself

1. Which label defines a zone?
2. What does `maxSkew: 1` mean?
3. Which value makes a spread rule hard?
4. Which objects can preemption delete?
5. Does preemption respect a `PodDisruptionBudget`?

<details>
<summary>Answers</summary>

1. `topology.kubernetes.io/zone`.
2. The domain counts may differ by at most one.
3. `DoNotSchedule`.
4. Pods with a lower priority.
5. No.

</details>

## 12. Quick reference

```bash
kubectl get nodes -L topology.kubernetes.io/zone
kubectl get priorityclass --sort-by=.value
kubectl get pod p -o jsonpath='{.spec.priorityClassName}'
kubectl get pods -o wide --sort-by=.spec.nodeName
kubectl get pdb -A                          # Disruption budgets
```

| Field | Meaning |
|-------|---------|
| `topologyKey` | Domain label |
| `maxSkew` | Allowed imbalance |
| `whenUnsatisfiable` | Hard or soft |
| `minDomains` | Minimum domains |
| `value` | Priority number |
