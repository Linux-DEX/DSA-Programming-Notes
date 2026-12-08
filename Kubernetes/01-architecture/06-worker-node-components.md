---
title: Worker node components
section: 01-architecture
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, architecture, node, kubelet]
status: draft
---

# Worker node components

## 1. Summary

A worker node runs three main parts: the kubelet, the container runtime, and `kube-proxy`. The kubelet starts and watches pods. The runtime runs containers. `kube-proxy` sends `Service` traffic to pods.

## 2. Why it matters

Most production incidents show up on the node. A `NotReady` node stops new pods. A full disk stops image pulls. A kubelet restart can leave stale containers. Knowing the node parts tells you which log to read.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Kubelet** | The agent that runs and reports pods. |
| **Container runtime** | The software that starts containers, for example `containerd`. |
| **CRI** | The interface between the kubelet and the runtime. |
| **`kube-proxy`** | The component that programs `Service` routing. |
| **Pod CIDR** | The IP range for pods on a node. |
| **Eviction** | The removal of pods when the node is low on resources. |
| **Node condition** | A status flag such as `Ready` or `MemoryPressure`. |

## 4. How it works

The kubelet registers the node with the API server. It sends a heartbeat every few seconds through a `Lease` object.

The kubelet watches for pods that the scheduler assigns to its node. For each pod, it calls the runtime through the CRI. The runtime pulls the image and starts the containers.

The kubelet runs the probes and restarts containers that fail. It also mounts volumes and reports the pod status.

`kube-proxy` watches `Service` and `EndpointSlice` objects. It writes iptables or IPVS rules, or `nftables` rules in newer versions. The rules send traffic from the `Service` IP to a pod IP.

The kubelet checks node resources. When free memory or disk drops below the thresholds, it evicts pods, lowest QoS class first.

> **NOTE:** On managed clusters, you control the node through its image and a bootstrap script. You cannot edit the kubelet flags directly. Use node pool settings or a `kubelet` configuration file in the image.

## 5. Diagrams

```mermaid
flowchart TD
  API[API server] --> KL[Kubelet]
  KL --> CRI[CRI runtime]
  CRI --> C[Containers]
  KL --> NET[CNI plugin]
  NET --> IP[Pod IP]
  KP[kube-proxy] --> RULE[Node routing rules]
```

The diagram shows the parts of one node and their links.

```mermaid
sequenceDiagram
  participant S as Scheduler
  participant K as Kubelet
  participant R as Runtime
  participant A as API server
  S->>A: Pod bound to node
  K->>A: Watch gets pod
  K->>R: RunPodSandbox
  R->>R: Pull image
  K->>R: StartContainer
  K->>A: Pod Running
```

The sequence shows how the kubelet starts one pod.

## 6. Example

A node has taints and a status that the kubelet reports:

```yaml
apiVersion: v1
kind: Node
metadata:
  name: worker-2
  labels:
    kubernetes.io/hostname: worker-2     # Default host label
    kubernetes.io/os: linux              # OS label for selectors
spec:
  taints:
    - key: node.kubernetes.io/unschedulable   # Set by cordon
      effect: NoSchedule
  podCIDR: 10.244.2.0/24                 # Range for this node
```

## 7. Procedure

1. Do this: check the node conditions.
   ```bash
   kubectl describe node worker-2 | grep -A7 Conditions
   ```
   Expected output:
   ```
   Type             Status
   MemoryPressure   False
   DiskPressure     False
   PIDPressure      False
   Ready            True
   ```
2. Do this: show the kubelet version and IP.
   ```bash
   kubectl get node worker-2 -o wide
   ```
3. Do this: list all pods on the node (changes nothing).
   ```bash
   kubectl get pods -A --field-selector spec.nodeName=worker-2
   ```
4. Do this: read the kubelet log on the node.
   ```bash
   journalctl -u kubelet -n 50 --no-pager
   ```
5. Do this: check the runtime status on the node.
   ```bash
   crictl info | head -20
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Node is `NotReady` | Kubelet cannot reach the API server | Check the kubelet log and the network. |
| `Evicted` pods | Disk or memory pressure | Free space and set proper requests. |
| `ErrImagePull` | Registry access or disk space | Check credentials and free disk. |
| Pod IP is unreachable | CNI plugin failed | Check the CNI pods and the routes. |
| `Service` has no traffic | `kube-proxy` rules are stale | Restart `kube-proxy` and check its log. |
| Container restarts often | Probe or OOM kill | Read `kubectl describe pod` for the reason. |

## 9. Best practices

1. Reserve resources for system daemons.
2. Keep the kubelet and runtime versions aligned with the control plane.
3. Monitor node conditions and disk usage.
4. Set the eviction thresholds for your workload.
5. Use one CNI plugin version across all nodes.

## 10. Related topics

- [Control plane](01-control-plane.md)
- [Pod network and CNI](../04-networking/01-pod-network-cni.md)
- [Services](../04-networking/02-services.md)
- [Node maintenance](../08-operations/05-node-maintenance.md)

## 11. Check yourself

1. Which component starts containers on a node?
2. What interface does the kubelet use to talk to the runtime?
3. What does `kube-proxy` program?
4. Which condition shows that a node cannot accept pods?
5. What happens when a node has disk pressure?

<details>
<summary>Answers</summary>

1. The container runtime, called by the kubelet.
2. CRI.
3. The rules that route `Service` traffic to pods.
4. `Ready` set to `False`.
5. The kubelet evicts pods until the pressure clears.

</details>

## 12. Quick reference

```bash
kubectl get nodes -o wide                # Node list
kubectl describe node worker-2           # Conditions and usage
kubectl get pods -A --field-selector spec.nodeName=worker-2
journalctl -u kubelet -n 100             # Kubelet log on the node
crictl ps                                # Containers on the node
crictl logs <id>                         # Container log on the node
```

| Component | Process | Log |
|-----------|---------|-----|
| Kubelet | `kubelet` | `journalctl -u kubelet` |
| Runtime | `containerd` | `journalctl -u containerd` |
| `kube-proxy` | Pod in `kube-system` | `kubectl logs` |
| CNI | Pod in `kube-system` | `kubectl logs` |
