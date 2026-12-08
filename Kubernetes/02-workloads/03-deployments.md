---
title: Deployments
section: 02-workloads
level: Beginner
k8s_version: 1.31
tags: [kubernetes, workloads, deployments, rollout]
status: draft
---

# Deployments

## 1. Summary

A `Deployment` manages a `ReplicaSet` and provides rolling updates with rollback. You declare the pod template and the replica count. The `Deployment` controller moves the cluster to that state without downtime.

## 2. Why it matters

Most stateless applications use a `Deployment`. It gives you declarative updates, revision history, and a controlled rollout. The `maxSurge` and `maxUnavailable` values decide the update speed and the capacity during the change.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Rollout** | The process that replaces pods with a new template. |
| **Revision** | One saved version of the pod template. |
| **`maxSurge`** | Extra pods allowed above the desired count. |
| **`maxUnavailable`** | Pods allowed to be unavailable during the update. |
| **`progressDeadlineSeconds`** | The time before a rollout is marked failed. |
| **Rollback** | The return to an earlier revision. |

## 4. How it works

A template change creates a new `ReplicaSet` with a new pod-template-hash label. The old set stays at its count.

The controller scales the new set up and the old set down. The step size follows `maxSurge` and `maxUnavailable`.

The rollout continues while new pods become ready. If new pods do not become ready within `progressDeadlineSeconds`, the rollout stops with the reason `ProgressDeadlineExceeded`.

The controller keeps old `ReplicaSet` objects for the number of revisions in `revisionHistoryLimit`.

`kubectl rollout undo` sets the template back to an earlier revision. That creates another new `ReplicaSet`.

> **NOTE:** A `Deployment` suits stateless pods. For stable names and per-pod storage, use a `StatefulSet`; see [StatefulSet](04-statefulset.md).

## 5. Diagrams

```mermaid
flowchart TD
  DEP[Deployment v2] --> NEW[New ReplicaSet]
  DEP --> OLD[Old ReplicaSet]
  NEW --> N1[New pods]
  OLD --> O1[Old pods]
  O1 -.->|Scale down| OLD
```

The diagram shows two sets during a rolling update.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant API as API server
  participant DC as Deployment controller
  participant RS as ReplicaSets
  U->>API: Apply new image
  API->>DC: Template change
  DC->>RS: Create new set
  DC->>RS: Scale up new, down old
  RS-->>DC: Pods ready
  DC-->>API: Rollout complete
```

The sequence shows the steps of a rolling update.

## 6. Example

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
spec:
  replicas: 3                        # Desired pods
  revisionHistoryLimit: 5            # Old sets to keep
  progressDeadlineSeconds: 300       # Fail the rollout after 5 minutes
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxSurge: 1                    # One extra pod
      maxUnavailable: 0              # No capacity loss
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
        - name: nginx
          image: nginx:1.27          # Change this line for an update
          ports:
            - containerPort: 80
          readinessProbe:
            httpGet:
              path: /
              port: 80
```

## 7. Procedure

1. Do this: create the deployment (changes the cluster).
   ```bash
   kubectl apply -f deployment.yaml
   ```
   Expected output:
   ```
   deployment.apps/web created
   ```
2. Do this: check the rollout status.
   ```bash
   kubectl rollout status deployment/web
   ```
   Expected output:
   ```
   deployment "web" successfully rolled out
   ```
3. Do this: update the image (changes the cluster).
   ```bash
   kubectl set image deployment/web nginx=nginx:1.27.1
   ```
   Expected output:
   ```
   deployment.apps/web image updated
   ```
4. Do this: show the revision history.
   ```bash
   kubectl rollout history deployment/web
   ```
5. Do this: roll back to revision 1 (changes the cluster).
   ```bash
   kubectl rollout undo deployment/web --to-revision=1
   ```
6. Do this: pause and resume a rollout (changes the cluster).
   ```bash
   kubectl rollout pause deployment/web
   kubectl rollout resume deployment/web
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Rollout is stuck | New pods are not ready | Run `kubectl describe pod` and check the probe. |
| `ProgressDeadlineExceeded` | Image or probe problem | Fix the cause and apply again. |
| Zero available pods | `maxUnavailable: 100%` | Lower the value to 0 or 25%. |
| Rollback does nothing | The revision number is wrong | Run `kubectl rollout history`. |
| Old pods stay | `revisionHistoryLimit` too high | Set the limit to 3 to 5. |
| Update is too slow | `maxSurge: 0` with `maxUnavailable: 0` | Increase one of the values. |

## 9. Best practices

1. Use `maxUnavailable: 0` for production services.
2. Add readiness probes, or rolling updates have no gate.
3. Set `revisionHistoryLimit` to between 3 and 5.
4. Set `progressDeadlineSeconds` for your startup time.
5. Change the image through a manifest in version control, not `kubectl set image`.

## 10. Related topics

- [ReplicaSet](02-replicaset.md)
- [StatefulSet](04-statefulset.md)
- [Probes and lifecycle](07-probes-and-lifecycle.md)
- [HPA, VPA, Cluster Autoscaler](../06-scheduling-scaling/04-hpa-vpa-cluster-autoscaler.md)

## 11. Check yourself

1. What does a template change create?
2. Which two fields control the rollout step size?
3. What command shows the rollout progress?
4. Why add a readiness probe to a `Deployment`?
5. What does `kubectl rollout undo` change?

<details>
<summary>Answers</summary>

1. A new `ReplicaSet`.
2. `maxSurge` and `maxUnavailable`.
3. `kubectl rollout status`.
4. It holds the rollout until new pods can serve traffic.
5. It sets the template to an earlier revision.

</details>

## 12. Quick reference

```bash
kubectl create deployment web --image=nginx:1.27   # Create (changes the cluster)
kubectl get deploy,rs,pods -l app=web              # Full tree
kubectl rollout status deploy/web                  # Progress
kubectl rollout history deploy/web                 # Revisions
kubectl rollout undo deploy/web                    # Previous version
kubectl rollout restart deploy/web                 # Recreate pods
kubectl scale deploy/web --replicas=5              # Change count
kubectl autoscale deploy/web --min=2 --max=10 --cpu-percent=70  # HPA
```

| Field | Meaning |
|-------|---------|
| `spec.replicas` | Desired pods |
| `spec.strategy` | `RollingUpdate` or `Recreate` |
| `spec.minReadySeconds` | Wait time before a pod counts as available |
| `status.conditions` | Rollout state |
