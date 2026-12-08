---
title: Control plane
section: 01-architecture
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, architecture, control-plane]
status: draft
---

# Control plane

## 1. Summary

The control plane is the set of components that store cluster state and make decisions. It has four main parts: the API server, `etcd`, the scheduler, and the controller manager. Nodes never make cluster-wide decisions; they only run assignments.

## 2. Why it matters

Every cluster action passes through the control plane. A slow control plane makes every operation slow. A control plane outage stops new pods but keeps existing pods running. High availability protects this path.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **API server** | The front door that validates and stores objects. |
| **`etcd`** | The key-value store that holds state. |
| **Leader election** | The method that chooses one active instance. |
| **Static pod** | A pod that the kubelet starts from a local file. |
| **`kubeconfig`** | The file that holds cluster endpoints and credentials. |
| **Quorum** | The majority of `etcd` members that must agree. |

## 4. How it works

The API server receives requests over HTTPS. It authenticates the caller, checks the authorization, runs admission, and writes the object to `etcd`.

The scheduler and the controllers watch the API server for changes. They do not read `etcd` directly.

The scheduler watches for pods without a `nodeName`. It filters and scores nodes, then writes a binding object.

The controller manager runs many controllers in one process. Examples are the deployment controller, the node controller, and the endpoint controller.

In a high-availability setup, three or more control plane nodes run. Each has its own API server and `etcd` member. Only one scheduler and one controller manager lead at a time; the others wait for the lease.

> **NOTE:** Kubernetes 1.31 supports the removal of in-tree cloud providers. Cloud integrations now use an external cloud controller manager.

## 5. Diagrams

```mermaid
flowchart TD
  KC[kubectl] --> LB[Load balancer]
  LB --> A1[API server 1]
  LB --> A2[API server 2]
  A1 --> E1[(etcd 1)]
  A2 --> E1
  A1 --> S[Scheduler]
  A1 --> CM[Controller manager]
```

The diagram shows that all clients reach the API servers through one endpoint.

```mermaid
sequenceDiagram
  participant C as Client
  participant A as API server
  participant E as etcd
  C->>A: HTTPS request
  A->>A: Authn and authz
  A->>A: Admission
  A->>E: Write object
  E-->>A: Commit index
  A-->>C: Response
```

The sequence shows the order of checks before a write.

## 6. Example

A high-availability control plane runs as static pods on each control plane node:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: kube-apiserver            # Static pod name
  namespace: kube-system
  labels:
    component: kube-apiserver     # Label that tools select
spec:
  hostNetwork: true               # Uses the host network
  priorityClassName: system-node-critical   # Highest priority
  containers:
    - name: kube-apiserver
      image: registry.k8s.io/kube-apiserver:v1.31.0
      command:
        - kube-apiserver
        - --etcd-servers=https://127.0.0.1:2379   # Local etcd member
        - --secure-port=6443                       # Client port
        - --authorization-mode=Node,RBAC           # Authz chain
```

The kubelet reads this file from `/etc/kubernetes/manifests/`.

## 7. Procedure

1. Do this: show the API server endpoint that your context uses.
   ```bash
   kubectl config view --minify -o jsonpath='{.clusters[0].cluster.server}'
   ```
2. Do this: list the control plane pods.
   ```bash
   kubectl get pods -n kube-system -l tier=control-plane
   ```
   Expected output on a `kubeadm` cluster:
   ```
   NAME                             READY   STATUS    RESTARTS   AGE
   etcd-cp                          1/1     Running   0          10d
   kube-apiserver-cp                1/1     Running   0          10d
   kube-controller-manager-cp       1/1     Running   0          10d
   kube-scheduler-cp                1/1     Running   0          10d
   ```
3. Do this: read the scheduler log.
   ```bash
   kubectl logs -n kube-system -l component=kube-scheduler --tail=20
   ```
4. Do this: check the leader lease.
   ```bash
   kubectl get lease -n kube-system kube-scheduler
   ```
5. Do this: verify API health.
   ```bash
   kubectl get --raw='/readyz?verbose'
   ```
   Expected output ends with `readyz check passed`.

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `kubectl` times out | Load balancer or API server is down | Check the endpoint and the `kube-apiserver` pod. |
| `etcd` has no leader | Quorum is lost | Restore one member or restore from backup. |
| No pod is scheduled | No active scheduler leader | Check the lease and the scheduler log. |
| Deployments do not create pods | Controller manager is down | Check the controller manager log. |
| API returns `Unauthorized` | Expired client certificate | Renew the certificate or the token. |

## 9. Best practices

1. Use three or five control plane nodes.
2. Put control plane traffic on a separate network.
3. Back up `etcd` on a schedule.
4. Monitor API server latency and error rate.
5. Keep the control plane version at or above the node version.

## 10. Related topics

- [API server](02-api-server.md)
- [`etcd`](03-etcd.md)
- [Scheduler](04-scheduler.md)
- [Controller manager](05-controller-manager.md)
- [Cluster big picture](../00-overview/03-cluster-big-picture.md)

## 11. Check yourself

1. Which component writes to `etcd`?
2. How many `etcd` members need a quorum of three?
3. What is a static pod?
4. Which component binds pods to nodes?
5. What happens to running pods when the control plane stops?

<details>
<summary>Answers</summary>

1. Only the API server.
2. Two members.
3. A pod that the kubelet starts from a file on the node.
4. The scheduler.
5. They keep running; new changes wait.

</details>

## 12. Quick reference

```bash
kubectl get pods -n kube-system           # Control plane pods
kubectl logs -n kube-system kube-apiserver-cp   # API server log
kubectl get lease -n kube-system          # Leader leases
kubectl get --raw='/healthz'              # Health check
kubectl get componentstatuses             # Legacy status (deprecated)
```

| Component | Port | Purpose |
|-----------|------|---------|
| `kube-apiserver` | 6443 | API requests |
| `etcd` | 2379 and 2380 | Store and peer traffic |
| `kube-scheduler` | 10259 | Metrics and health |
| `kube-controller-manager` | 10257 | Metrics and health |
