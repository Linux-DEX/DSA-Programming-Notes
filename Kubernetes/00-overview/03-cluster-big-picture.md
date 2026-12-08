---
title: Cluster big picture
section: 00-overview
level: Beginner
k8s_version: 1.31
tags: [kubernetes, cluster, architecture]
status: draft
---

# Cluster big picture

## 1. Summary

A cluster has one control plane and one or more nodes. The control plane stores state and makes decisions. The nodes run pods. A set of standard components connects the two parts.

## 2. Why it matters

You cannot debug a pod without knowing which component owns each step. A `Pending` pod is a scheduler problem. A missing log is a kubelet or runtime problem. A rejected manifest is an API server problem. This map tells you where to look first.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Control plane** | The components that store state and make decisions. |
| **Node** | A machine that runs pods. |
| **`etcd`** | The key-value store for all cluster state. |
| **Kubelet** | The node agent that starts and monitors pods. |
| **`kube-proxy`** | The node component that programs `Service` rules. |
| **Add-on** | An optional cluster component, for example CoreDNS. |
| **Managed cluster** | A cluster whose control plane the provider operates. |

## 4. How it works

The API server is the only component that reads and writes `etcd`. All other components use the API server.

The scheduler watches for pods without a node. It chooses a node and writes the binding.

The controller manager runs the built-in controllers. Each controller watches one object type and corrects drift.

Each node runs a kubelet and a container runtime. The kubelet watches for pods that the API server assigns to its node. It starts and stops containers and reports status.

`kube-proxy` or a network plugin programs the rules that send traffic to pod IP addresses. CoreDNS gives names to `Service` objects.

> **NOTE:** Managed clusters hide the control plane. You see the nodes but not the control plane machines. The component list is the same.

## 5. Diagrams

```mermaid
flowchart TD
  subgraph CP[Control plane]
    API[API server]
    ETCD[(etcd)]
    SCH[Scheduler]
    CM[Controller manager]
  end
  subgraph N1[Node 1]
    K1[Kubelet]
    P1[Pods]
  end
  subgraph N2[Node 2]
    K2[Kubelet]
    P2[Pods]
  end
  API --> ETCD
  SCH --> API
  CM --> API
  K1 --> API
  K2 --> API
  K1 --> P1
  K2 --> P2
```

The diagram shows that every component talks to the API server, and only the API server talks to `etcd`.

```mermaid
sequenceDiagram
  participant Dev as kubectl
  participant API as API server
  participant CM as Controllers
  participant S as Scheduler
  participant K as Kubelet
  Dev->>API: Create Deployment
  API->>CM: Watch event
  CM->>API: Create Pod
  S->>API: Bind Pod to node
  K->>API: Get assigned Pods
  K->>K: Start container
```

The sequence shows the order of the calls between the cluster parts.

## 6. Example

```yaml
apiVersion: v1        # Core API group
kind: Node            # Node objects are cluster-scoped
metadata:
  name: worker-1      # Name that the kubelet registers
  labels:
    topology.kubernetes.io/zone: zone-a   # Zone label for scheduling
status:
  capacity:
    cpu: "4"          # Total CPU on the node
    memory: 16Gi      # Total memory on the node
  allocatable:
    cpu: "3900m"      # CPU that pods can use
    memory: 15Gi      # Memory that pods can use
```

You do not create `Node` objects by hand. The kubelet registers the node. Read the object with `kubectl get node worker-1 -o yaml`.

## 7. Procedure

1. Do this: check the control plane endpoint.
   ```bash
   kubectl cluster-info
   ```
   Expected output:
   ```
   Kubernetes control plane is running at https://127.0.0.1:6443
   CoreDNS is running at https://127.0.0.1:6443/api/v1/namespaces/kube-system/services/kube-dns:dns/proxy
   ```
2. Do this: list the nodes.
   ```bash
   kubectl get nodes -o wide
   ```
3. Do this: list the control plane pods.
   ```bash
   kubectl get pods -n kube-system
   ```
   Expected output includes `kube-apiserver`, `etcd`, `kube-scheduler`, `coredns`, and `kube-proxy`.
4. Do this: show the `kube-proxy` pods on the nodes.
   ```bash
   kubectl get pods -n kube-system -l k8s-app=kube-proxy
   ```
5. Do this: create a test pod and find its node (changes the cluster).
   ```bash
   kubectl run who --image=nginx:1.27
   kubectl get pod who -o wide
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `nodes` list is empty | The kubelet is down or has no kubeconfig | Check the kubelet service on the node. |
| Pods stay in `Pending` | Scheduler is down or no node fits | Check `kube-scheduler` logs and node requests. |
| DNS names do not resolve | CoreDNS is down | Check the CoreDNS pods in `kube-system`. |
| API calls are slow | `etcd` is slow or overloaded | Check `etcd` disk latency and size. |
| Node shows `NotReady` | The kubelet cannot reach the API server | Check network rules and the kubelet log. |

## 9. Best practices

1. Run three control plane nodes in production.
2. Put `etcd` on fast local disks.
3. Keep the node count above two for rolling upgrades.
4. Monitor the API server latency and the `etcd` size.
5. Use one cluster for one purpose, not for all environments.

## 10. Related topics

- [What is Kubernetes](01-what-is-kubernetes.md)
- [Control plane](../01-architecture/01-control-plane.md)
- [Worker node components](../01-architecture/06-worker-node-components.md)
- [Scheduling flow](../06-scheduling-scaling/01-scheduling-flow.md)

## 11. Check yourself

1. Which component is the only writer to `etcd`?
2. Which component binds a pod to a node?
3. Which node component starts containers?
4. Which add-on resolves `Service` names?
5. What does a `NotReady` node mean?

<details>
<summary>Answers</summary>

1. The API server.
2. The scheduler.
3. The kubelet.
4. CoreDNS.
5. The kubelet cannot report a healthy status to the API server.

</details>

## 12. Quick reference

```bash
kubectl cluster-info                    # Control plane endpoint
kubectl get nodes -o wide               # Nodes, IPs, versions
kubectl describe node worker-1          # Capacity and pods
kubectl get pods -n kube-system         # Cluster components
kubectl api-resources                   # All resource types
```

| Part | Runs as |
|------|---------|
| `kube-apiserver` | Static pod or provider service |
| `etcd` | Static pod or external cluster |
| `kube-scheduler` | Static pod |
| `kube-controller-manager` | Static pod |
| `kubelet` | System service on the node |
| `kube-proxy` | `DaemonSet` |
