---
title: Controller manager
section: 01-architecture
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, architecture, controllers, reconciliation]
status: draft
---

# Controller manager

## 1. Summary

The controller manager (`kube-controller-manager`) runs the built-in controllers in one process. Each controller watches one object type and moves the actual state to the desired state. It is the part of Kubernetes that acts.

## 2. Why it matters

Controllers explain most self-healing behavior. If a pod is deleted, the `ReplicaSet` controller creates a new pod. If a node stops reporting, the node controller marks it `NotReady`. When a workload does nothing, the controller is the first place to look.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Controller** | A loop that compares desired and actual state. |
| **Reconciliation** | One pass of that loop. |
| **Informer** | A local cache that receives watch events. |
| **Work queue** | The list of keys that a controller must process. |
| **Owner reference** | The link from a child object to its parent. |
| **Garbage collection** | The deletion of objects without a valid owner. |
| **Leader election** | The method that keeps one instance active. |

## 4. How it works

Each controller starts an informer for its resource type. The informer receives watch events and updates a local cache.

A change adds the object key to a work queue. A worker takes a key, reads the object, and compares the actual state with the desired state.

If the states differ, the controller sends a write to the API server. Examples are creating a pod, updating a status field, or deleting a stale object.

Controllers are idempotent. A repeated reconciliation makes no new change.

The `Deployment` controller creates a `ReplicaSet` for each template version. The `ReplicaSet` controller creates pods. The node controller adds conditions to nodes. The endpoint controller fills `Endpoints` and `EndpointSlice` objects from ready pods.

> **NOTE:** In a high-availability cluster, the instances use a lease to elect one leader. Only the leader reconciles. The `kube-controller-manager` is not the same as `cloud-controller-manager`.

## 5. Diagrams

```mermaid
flowchart TD
  W[Watch event] --> Q[Work queue]
  Q --> C[Controller loop]
  C --> D{Desired equals actual?}
  D -->|No| A[Write to API]
  D -->|Yes| N[No change]
  A --> W
```

The diagram shows the closed loop that keeps the cluster at the declared state.

```mermaid
sequenceDiagram
  participant D as Deployment
  participant RC as ReplicaSet controller
  participant RS as ReplicaSet
  participant P as Pods
  D->>RC: New template
  RC->>RS: Create ReplicaSet
  RS->>P: Create 3 Pods
  P-->>RS: Status ready
```

The sequence shows the chain from a `Deployment` to pods.

## 6. Example

A `Deployment` and its owner chain:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: api
spec:
  replicas: 2                    # Desired count
  selector:
    matchLabels:
      app: api
  template:
    metadata:
      labels:
        app: api
    spec:
      containers:
        - name: api
          image: ghcr.io/example/api:1.0
```

The `Deployment` controller adds `ownerReferences` to the `ReplicaSet`. The `ReplicaSet` controller adds `ownerReferences` to each pod. Garbage collection uses these links.

## 7. Procedure

1. Do this: list the running controller manager pod.
   ```bash
   kubectl get pods -n kube-system -l component=kube-controller-manager
   ```
2. Do this: show the owner chain of a pod.
   ```bash
   kubectl get pod -l app=api -o jsonpath='{.items[0].metadata.ownerReferences[0].kind}'
   ```
   Expected output:
   ```
   ReplicaSet
   ```
3. Do this: delete one pod (changes the cluster).
   ```bash
   kubectl delete pod -l app=api --wait=false
   ```
4. Do this: watch the replacement.
   ```bash
   kubectl get pods -l app=api -w
   ```
   Expected output: the deleted pods go to `Terminating` and new pods appear.
5. Do this: read the controller log.
   ```bash
   kubectl logs -n kube-system -l component=kube-controller-manager --tail=20
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Deleted pods come back | A controller still manages them | Delete the parent object. |
| `Deployment` has no `ReplicaSet` | Controller manager is down | Check the log and the leader lease. |
| Service has no endpoints | Endpoint controller sees no ready pods | Check the pod readiness and the selector. |
| Orphan objects stay after delete | Finalizer blocks deletion | Remove the finalizer after cleanup. |
| Constant churn of pods | Template changes or a failing probe | Check the events and the probe settings. |

## 9. Best practices

1. Never edit pods that a controller owns.
2. Use `kubectl delete deployment` to remove a workload.
3. Keep finalizers short and idempotent.
4. Monitor controller work-queue depth.
5. Let controllers replace pods; do not repair pods by hand.

## 10. Related topics

- [Deployments](../02-workloads/03-deployments.md)
- [ReplicaSet](../02-workloads/02-replicaset.md)
- [Control plane](01-control-plane.md)
- [CRDs and operators](../09-ecosystem/01-crd-operators.md)

## 11. Check yourself

1. What does a controller compare?
2. What is an owner reference used for?
3. Which controller creates pods for a `ReplicaSet`?
4. Why is a reconciliation loop idempotent?
5. What must you delete to remove a managed workload?

<details>
<summary>Answers</summary>

1. The desired state and the actual state.
2. Garbage collection of child objects.
3. The `ReplicaSet` controller.
4. A repeated pass makes the same result and no extra change.
5. The parent object, for example the `Deployment`.

</details>

## 12. Quick reference

```bash
kubectl get pods -n kube-system -l component=kube-controller-manager
kubectl logs -n kube-system kube-controller-manager-cp --tail=50
kubectl get rs -o wide                  # ReplicaSets
kubectl get events --sort-by=.lastTimestamp | tail
kubectl get pod p -o yaml | grep -A3 ownerReferences
```

| Controller | Watches |
|------------|---------|
| Deployment | `Deployment` |
| ReplicaSet | `ReplicaSet` |
| Node | `Node` |
| EndpointSlice | `Service` and pods |
| Job | `Job` |
| Namespace | `Namespace` |
