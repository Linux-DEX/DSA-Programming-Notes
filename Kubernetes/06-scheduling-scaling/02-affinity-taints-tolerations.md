---
title: Affinity, taints, tolerations
section: 06-scheduling-scaling
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, scheduling, affinity, taints]
status: draft
---

# Affinity, taints, tolerations

## 1. Summary

Affinity describes where a pod wants to run. A taint marks a node to repel pods. A toleration lets a pod accept a taint. Affinity pulls pods to nodes; taints push pods away.

## 2. Why it matters

These rules separate workloads by hardware, team, or criticality. They keep noisy jobs off production nodes. They also keep GPU pods on GPU nodes. A wrong taint or toleration leaves pods `Pending` or puts them in the wrong place.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`nodeSelector`** | A simple hard label match. |
| **Node affinity** | A richer node rule with hard and soft forms. |
| **Pod affinity** | A rule about pods that already run nearby. |
| **Pod anti-affinity** | A rule that keeps pods apart. |
| **Taint** | A node mark with a key, a value, and an effect. |
| **Toleration** | A pod mark that accepts a taint. |
| **Effect** | `NoSchedule`, `PreferNoSchedule`, or `NoExecute`. |

## 4. How it works

`nodeSelector` is a map of labels. A node must have every label.

Node affinity uses `matchExpressions` with operators such as `In`, `NotIn`, `Exists`, and `Gt`. `requiredDuringSchedulingIgnoredDuringExecution` is a hard rule. `preferredDuringSchedulingIgnoredDuringExecution` is a soft rule with a weight.

Pod affinity matches labels of other pods in a topology domain, for example a zone. Pod anti-affinity spreads pods apart. Both cost scheduler time when the cluster is large.

A taint has an effect. `NoSchedule` blocks new pods. `PreferNoSchedule` is a soft version. `NoExecute` also evicts running pods that do not tolerate it.

A toleration matches a taint by key, value, and effect. `operator: Exists` matches any value.

> **NOTE:** A toleration allows scheduling on a tainted node; it does not require it. Add node affinity to force the placement.

## 5. Diagrams

```mermaid
flowchart TD
  POD[Scheduled pod] --> A{Affinity passes?}
  A -->|No| SKIP[Node skipped]
  A -->|Yes| T{Node taint tolerated?}
  T -->|No| SKIP
  T -->|Yes| OK[Pod on node]
```

The diagram shows the two gates that a node must pass.

```mermaid
sequenceDiagram
  participant P as Pod spec
  participant S as Scheduler
  participant N as GPU node
  P->>S: Required affinity gpu=true
  S->>N: Check taint nvidia.com/gpu
  N-->>S: Toleration present
  S->>N: Bind pod
```

The sequence shows a pod that needs a tainted node.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: trainer
spec:
  tolerations:
    - key: nvidia.com/gpu        # Accept the GPU taint
      operator: Equal
      value: "true"
      effect: NoSchedule
  affinity:
    nodeAffinity:
      requiredDuringSchedulingIgnoredDuringExecution:   # Hard rule
        nodeSelectorTerms:
          - matchExpressions:
              - key: node-pool
                operator: In
                values: ["gpu"]
  containers:
    - name: train
      image: ghcr.io/example/trainer:1.0
      resources:
        limits:
          nvidia.com/gpu: 1      # Request one GPU
```

Mark a node for a dedicated workload:

```bash
kubectl taint nodes worker-3 dedicated=batch:NoSchedule   # Changes the cluster
```

## 7. Procedure

1. Do this: label a node (changes the cluster).
   ```bash
   kubectl label node worker-3 node-pool=gpu
   ```
2. Do this: add a taint (changes the cluster).
   ```bash
   kubectl taint node worker-3 dedicated=batch:NoSchedule
   ```
3. Do this: create a pod without a toleration (changes the cluster).
   ```bash
   kubectl run plain --image=nginx:1.27
   kubectl describe pod plain | grep -A2 Events
   ```
   Expected output: a message that names the untolerated taint, when the other nodes are full.
4. Do this: create the pod with the toleration and affinity (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
5. Do this: check the placement.
   ```bash
   kubectl get pod trainer -o wide
   ```
6. Do this: remove the taint (changes the cluster).
   ```bash
   kubectl taint node worker-3 dedicated=batch:NoSchedule-
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `had untolerated taint` | The pod has no matching toleration | Add the toleration. |
| `didn't match node affinity` | Labels or values differ | Check the node labels. |
| Pod lands on any node | The rule is soft | Change to `requiredDuringScheduling`. |
| Pods of one app share a node | No anti-affinity | Add pod anti-affinity by hostname. |
| Running pods are evicted | A `NoExecute` taint was added | Add the toleration or remove the taint. |

## 9. Best practices

1. Use `nodeSelector` for simple cases and affinity for complex rules.
2. Pair a GPU taint with a toleration and a required affinity.
3. Use pod anti-affinity for high availability across nodes.
4. Limit pod affinity to small topology domains.
5. Review taints during cluster upgrades.

## 10. Related topics

- [Scheduling flow](01-scheduling-flow.md)
- [Topology and priority](03-topology-priority.md)
- [Node maintenance](../08-operations/05-node-maintenance.md)

## 11. Check yourself

1. Which object pulls pods toward nodes?
2. Which object pushes pods away from nodes?
3. What does `operator: Exists` match?
4. Which effect evicts running pods?
5. Does a toleration require placement on a node?

<details>
<summary>Answers</summary>

1. Affinity or `nodeSelector`.
2. A taint.
3. Any value for the key.
4. `NoExecute`.
5. No; it only permits it.

</details>

## 12. Quick reference

```bash
kubectl label node n node-pool=gpu                    # Label (changes the cluster)
kubectl taint node n key=value:NoSchedule             # Taint (changes the cluster)
kubectl taint node n key=value:NoSchedule-            # Remove the taint
kubectl describe node n | grep -A3 Taints             # Show taints
kubectl get pods -o wide --field-selector spec.nodeName=worker-3
```

| Effect | Blocks new pods | Evicts running pods |
|--------|-----------------|---------------------|
| `NoSchedule` | Yes | No |
| `PreferNoSchedule` | Soft | No |
| `NoExecute` | Yes | Yes |
