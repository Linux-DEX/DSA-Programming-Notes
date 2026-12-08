---
title: ReplicaSet
section: 02-workloads
level: Beginner
k8s_version: 1.31
tags: [kubernetes, workloads, replicaset]
status: draft
---

# ReplicaSet

## 1. Summary

A `ReplicaSet` keeps a fixed number of identical pods running. It creates pods when the count is too low and deletes pods when the count is too high. A `Deployment` manages a `ReplicaSet` for each version.

## 2. Why it matters

The `ReplicaSet` is the self-healing layer below a `Deployment`. Its selector is how it adopts pods. A wrong selector causes two workloads to fight over the same pods. You rarely create `ReplicaSet` objects by hand, but you read them during rollouts.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Replica** | One pod that belongs to the set. |
| **Selector** | The label rule that finds the pods of the set. |
| **Template** | The pod blueprint for new pods. |
| **Owner reference** | The link that lets a `Deployment` manage the set. |
| **Surge** | Extra pods above the desired count during an update. |
| **Adoption** | The process of taking control of a matching pod. |

## 4. How it works

The controller lists pods that match `spec.selector`. It compares the count with `spec.replicas`.

If the count is low, the controller creates pods from `spec.template`. If the count is high, it deletes pods.

Each new pod gets an `ownerReferences` entry for the `ReplicaSet`. Garbage collection deletes the pods when the set is removed.

The selector is immutable after creation. The template is mutable, but a change does not update existing pods. The controller creates new pods with the new template and deletes the old ones.

A `Deployment` holds a hash in each `ReplicaSet` label. A new template creates a new `ReplicaSet`; the old one scales down.

> **WARNING:** Do not create pods that match a `ReplicaSet` selector. The controller can adopt them and delete them.

## 5. Diagrams

```mermaid
flowchart TD
  RS[ReplicaSet] --> S{Count equals replicas?}
  S -->|Too low| C[Create pod]
  S -->|Too high| D[Delete pod]
  C --> RS
  D --> RS
```

The diagram shows the simple correction loop of the controller.

```mermaid
sequenceDiagram
  participant D as Deployment
  participant RS as ReplicaSet
  participant P as Pods
  D->>RS: Scale to 3
  RS->>P: Create pod 1
  RS->>P: Create pod 2
  RS->>P: Create pod 3
  P-->>RS: All ready
```

The sequence shows that one set creates all its pods.

## 6. Example

```yaml
apiVersion: apps/v1
kind: ReplicaSet
metadata:
  name: web-rs
spec:
  replicas: 2                 # Desired number of pods
  selector:
    matchLabels:
      app: web                # Must match the template labels
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
        - name: nginx
          image: nginx:1.27
          resources:
            requests:
              cpu: 100m
              memory: 64Mi
```

## 7. Procedure

1. Do this: create the set (changes the cluster).
   ```bash
   kubectl apply -f replicaset.yaml
   ```
   Expected output:
   ```
   replicaset.apps/web-rs created
   ```
2. Do this: check the desired and ready counts.
   ```bash
   kubectl get rs web-rs
   ```
   Expected output:
   ```
   NAME     DESIRED   CURRENT   READY   AGE
   web-rs   2         2         2       10s
   ```
3. Do this: delete one pod (changes the cluster).
   ```bash
   kubectl delete pod -l app=web --wait=false
   ```
4. Do this: watch the replacement.
   ```bash
   kubectl get pods -l app=web -w
   ```
5. Do this: scale the set (changes the cluster).
   ```bash
   kubectl scale rs web-rs --replicas=3
   ```
6. Do this: delete the set and its pods (changes the cluster).
   ```bash
   kubectl delete rs web-rs
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `selector does not match template labels` | Labels differ from the selector | Make the template labels match. |
| Pods are deleted at once | Another set has the same selector | Use a unique label. |
| `0/2` ready | Template is invalid or the image fails | Describe a pod and read the events. |
| Scale has no effect | A `Deployment` owns the set | Scale the `Deployment` instead. |
| Set has more pods than desired | Orphan pods match the selector | Delete the extra pods. |

## 9. Best practices

1. Create `ReplicaSet` objects only through a `Deployment`.
2. Use a unique selector for each workload.
3. Keep the template labels and the selector identical.
4. Set resource requests in the template.
5. Read `ReplicaSet` objects during rollout checks.

## 10. Related topics

- [Deployments](03-deployments.md)
- [Pods](01-pods.md)
- [Controller manager](../01-architecture/05-controller-manager.md)

## 11. Check yourself

1. What does a `ReplicaSet` keep constant?
2. Can you change the selector after creation?
3. What does a `Deployment` create for each version?
4. What happens to a matching orphan pod?
5. Which field holds the desired count?

<details>
<summary>Answers</summary>

1. The number of matching pods.
2. No; the selector is immutable.
3. A new `ReplicaSet` with a pod template hash label.
4. The set adopts it or deletes it to reach the desired count.
5. `spec.replicas`.

</details>

## 12. Quick reference

```bash
kubectl get rs                          # List sets
kubectl describe rs web-rs              # Events and selector
kubectl scale rs web-rs --replicas=5    # Change count (changes the cluster)
kubectl get pods -l app=web             # Pods of the set
kubectl get rs -o wide                  # Images per set
```

| Field | Meaning |
|-------|---------|
| `spec.replicas` | Desired count |
| `spec.selector` | Pod label rule |
| `spec.template` | Pod blueprint |
| `metadata.ownerReferences` | Managing parent |
