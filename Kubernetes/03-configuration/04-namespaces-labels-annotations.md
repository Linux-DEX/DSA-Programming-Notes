---
title: Namespaces, labels, annotations
section: 03-configuration
level: Beginner
k8s_version: 1.31
tags: [kubernetes, configuration, namespaces, labels]
status: draft
---

# Namespaces, labels, annotations

## 1. Summary

A namespace groups names and scopes access control and quotas. A label identifies an object for selection. An annotation stores data for tools. These three objects organize a cluster.

## 2. Why it matters

Without namespaces, two teams collide on the same object names. Without labels, a `Service` cannot find its pods. Without annotations, tools lose the metadata they need. Almost every policy in Kubernetes works through these three mechanisms.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Namespace** | A logical partition of cluster names. |
| **Label** | A key and a value for selection, for example `app=web`. |
| **Annotation** | A key and a value for non-identifying data. |
| **Selector** | A rule that matches labels. |
| **`ResourceQuota`** | A cap on resources in a namespace. |
| **`LimitRange`** | Defaults and caps for one object. |
| **Cluster-scoped object** | An object without a namespace, such as `Node`. |

## 4. How it works

Most objects live in a namespace. Names must be unique inside one namespace. Objects in different namespaces can have the same name.

Labels are for selection. A `Service`, a `Deployment` selector, and `kubectl -l` all use labels. Label values are limited in length and character set.

Annotations hold longer and freer data. Tools such as `kubectl.kubernetes.io/last-applied-configuration` and ingress controllers store data here.

A namespace deletion removes all its objects. A `ResourceQuota` limits the total requests, the object count, and the storage in a namespace.

> **NOTE:** Four namespaces exist at start: `default`, `kube-system`, `kube-public`, and `kube-node-lease`. Only `kube-system` holds cluster components.

## 5. Diagrams

```mermaid
flowchart TD
  C[Cluster] --> NS1[Namespace dev]
  C --> NS2[Namespace prod]
  C --> NS3[kube-system]
  NS1 --> L1[Labels app=web]
  NS2 --> L2[Labels app=web]
  L1 --> S1[Service selector]
```

The diagram shows that the same names and labels can repeat in different namespaces.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant A as API server
  participant Q as Quota
  participant P as Pod
  U->>A: Create pod in dev
  A->>Q: Check quota
  Q-->>A: Allowed
  A->>P: Store pod
  A-->>U: Created
```

The sequence shows the quota check in the request path.

## 6. Example

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: team-a
  labels:
    env: dev                    # Label for policy selection
---
apiVersion: v1
kind: ResourceQuota
metadata:
  name: team-a-quota
  namespace: team-a
spec:
  hard:
    requests.cpu: "10"          # Total requests
    requests.memory: 20Gi
    pods: "50"                  # Object count
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
  namespace: team-a
  annotations:
    owner: team-a@example.com   # Annotation for people
spec:
  replicas: 2
  selector:
    matchLabels:
      app: web                  # Selector uses labels
  template:
    metadata:
      labels:
        app: web
        env: dev
```

## 7. Procedure

1. Do this: create a namespace (changes the cluster).
   ```bash
   kubectl create namespace team-a
   ```
   Expected output:
   ```
   namespace/team-a created
   ```
2. Do this: set the namespace as the default for your context.
   ```bash
   kubectl config set-context --current --namespace=team-a
   ```
3. Do this: list objects in the namespace only.
   ```bash
   kubectl get pods
   ```
4. Do this: list objects in all namespaces.
   ```bash
   kubectl get pods -A
   ```
5. Do this: select objects by label.
   ```bash
   kubectl get pods -l app=web,env=dev
   ```
6. Do this: add a label (changes the cluster).
   ```bash
   kubectl label pod api tier=backend
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `NotFound` for an existing object | Wrong namespace | Add `-n` or set the context namespace. |
| `Service` has no endpoints | Selector does not match the pod labels | Check `kubectl get pods --show-labels`. |
| Pod creation is denied | A quota is full | Check `kubectl describe quota`. |
| Label value is rejected | Invalid characters or length | Use a short alphanumeric value. |
| Namespace deletion is stuck | A finalizer is open | Find the resource and remove the finalizer. |

## 9. Best practices

1. Use one namespace for each team or environment.
2. Set a `ResourceQuota` on each shared namespace.
3. Use a common label set: `app`, `env`, `version`.
4. Keep labels for selection and annotations for tools.
5. Do not delete a namespace to clean one object.

## 10. Related topics

- [Resource requests and limits](03-resources-requests-limits.md)
- [Authentication and RBAC](../07-security/01-authn-authz-rbac.md)
- [Network policies](../04-networking/05-network-policies.md)

## 11. Check yourself

1. Which object is cluster-scoped?
2. What selects pods for a `Service`?
3. Where do tools keep metadata?
4. What does a `ResourceQuota` limit?
5. Why can two namespaces use the same object name?

<details>
<summary>Answers</summary>

1. For example a `Node` or a `PersistentVolume`.
2. A label selector.
3. In annotations.
4. The total resources and object counts in a namespace.
5. Names are unique only inside one namespace.

</details>

## 12. Quick reference

```bash
kubectl create namespace team-a           # Create (changes the cluster)
kubectl get namespaces                    # List
kubectl config set-context --current --namespace=team-a
kubectl get pods -A                       # All namespaces
kubectl get pods -l app=web               # Label selector
kubectl get pods --show-labels            # Show labels
kubectl label pod p tier=backend          # Add label
kubectl annotate pod p note=hello         # Add annotation
kubectl get quota -n team-a               # Quota use
```

| Label | Example value |
|-------|---------------|
| `app.kubernetes.io/name` | `web` |
| `app.kubernetes.io/version` | `1.0.0` |
| `env` | `dev`, `prod` |
| `topology.kubernetes.io/zone` | `zone-a` |
