---
title: DaemonSet
section: 02-workloads
level: Beginner
k8s_version: 1.31
tags: [kubernetes, workloads, daemonset, nodes]
status: draft
---

# DaemonSet

## 1. Summary

A `DaemonSet` runs one pod on each selected node. When you add a node, the set adds a pod to it. Use it for node-level agents such as log shippers, metric collectors, and network plugins.

## 2. Why it matters

Many platform services must run on every node. A `Deployment` cannot guarantee that. A `DaemonSet` also tolerates the control plane taint when you ask it to, so an agent can cover every machine.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Node selector** | The rule that limits the nodes of the set. |
| **Toleration** | The pod rule that allows a tainted node. |
| **Update strategy** | `RollingUpdate` or `OnDelete`. |
| **Host path** | A volume that mounts a directory from the node. |
| **Host network** | The setting that gives the pod the node network. |
| **System priority class** | A high class that protects node agents. |

## 4. How it works

The `DaemonSet` controller watches nodes and pods. For each node that matches the selector, it checks for a pod of the set.

If the node has no pod, the controller creates one. The controller places the pod through the normal scheduler, so taints and affinity still apply.

When a node is deleted, its pod is garbage collected. When you add a node, a new pod appears automatically.

With `RollingUpdate`, the controller replaces pods one node at a time. `maxUnavailable` limits how many pods go down together.

> **NOTE:** A `DaemonSet` pod can use `hostPath` and `hostNetwork`. Both break pod isolation, so use them only for trusted agents.

## 5. Diagrams

```mermaid
flowchart TD
  DS[DaemonSet agent] --> N1[Node 1 pod]
  DS --> N2[Node 2 pod]
  DS --> N3[Node 3 pod]
  NEW[New node] --> N4[New pod]
```

The diagram shows one pod per node and the pod that a new node receives.

```mermaid
sequenceDiagram
  participant C as DaemonSet controller
  participant A as API server
  participant N as New node
  C->>A: Watch nodes
  N->>A: Register
  A->>C: Node added
  C->>A: Create pod
  A->>N: Pod assigned
```

The sequence shows how a node gets its agent pod.

## 6. Example

```yaml
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: node-agent
  namespace: kube-system
spec:
  selector:
    matchLabels:
      app: node-agent
  updateStrategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 10%          # Replace 10 percent at a time
  template:
    metadata:
      labels:
        app: node-agent
    spec:
      priorityClassName: system-node-critical   # Protect the agent
      tolerations:
        - operator: Exists         # Run on tainted nodes too
      containers:
        - name: agent
          image: ghcr.io/example/node-agent:1.0
          resources:
            requests:
              cpu: 50m
              memory: 64Mi
          volumeMounts:
            - name: varlog
              mountPath: /var/log  # Read logs from the node
      volumes:
        - name: varlog
          hostPath:
            path: /var/log
```

## 7. Procedure

1. Do this: apply the set (changes the cluster).
   ```bash
   kubectl apply -f daemonset.yaml
   ```
   Expected output:
   ```
   daemonset.apps/node-agent created
   ```
2. Do this: count the pods and the nodes.
   ```bash
   kubectl get ds -n kube-system node-agent
   kubectl get nodes --no-headers | wc -l
   ```
   Expected output: `DESIRED` matches the node count.
3. Do this: list the pods with their nodes.
   ```bash
   kubectl get pods -n kube-system -l app=node-agent -o wide
   ```
4. Do this: check why a node has no pod.
   ```bash
   kubectl describe ds -n kube-system node-agent | tail -10
   ```
5. Do this: delete one agent pod (changes the cluster).
   ```bash
   kubectl delete pod -n kube-system -l app=node-agent --field-selector spec.nodeName=worker-1
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Missing pod on one node | The node has a taint | Add a toleration. |
| `DESIRED` lower than node count | `nodeSelector` excludes nodes | Widen the selector. |
| Pod is `Pending` on a node | Node resources are full | Lower the requests. |
| Agent misses control plane nodes | Control plane taint is not tolerated | Add the toleration for that taint. |
| Update is slow | `maxUnavailable` is too low | Raise the value. |

## 9. Best practices

1. Set resource requests; the agent runs everywhere.
2. Add `tolerations` for the taints that you intend to cover.
3. Use `system-node-critical` for node agents.
4. Prefer `RollingUpdate` with a small `maxUnavailable`.
5. Avoid `hostNetwork` unless the agent needs node ports.

## 10. Related topics

- [Affinity, taints, tolerations](../06-scheduling-scaling/02-affinity-taints-tolerations.md)
- [Worker node components](../01-architecture/06-worker-node-components.md)
- [Observability](../08-operations/02-observability.md)

## 11. Check yourself

1. How many pods does a `DaemonSet` run on a node?
2. What happens when you add a node?
3. Which field limits the nodes of the set?
4. Why does a node agent need a toleration?
5. What does `maxUnavailable` control?

<details>
<summary>Answers</summary>

1. One, if the node matches the selector.
2. The controller creates a pod on it.
3. `spec.template.spec.nodeSelector` or affinity.
4. To run on tainted nodes, for example the control plane.
5. How many agent pods can be down during an update.

</details>

## 12. Quick reference

```bash
kubectl get ds -A                        # All sets
kubectl get ds -n kube-system -o wide    # Node counts
kubectl rollout status ds/node-agent -n kube-system
kubectl delete ds node-agent             # Remove (changes the cluster)
kubectl get pods -n kube-system -l app=node-agent -o wide
```

| Field | Meaning |
|-------|---------|
| `spec.template.spec.nodeSelector` | Node filter |
| `spec.template.spec.tolerations` | Taint acceptance |
| `spec.updateStrategy` | `RollingUpdate` or `OnDelete` |
| `spec.template.spec.hostNetwork` | Use the node network |
