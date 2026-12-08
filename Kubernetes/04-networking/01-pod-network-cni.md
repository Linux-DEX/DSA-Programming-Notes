---
title: Pod network and CNI
section: 04-networking
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, networking, cni, pods]
status: draft
---

# Pod network and CNI

## 1. Summary

Every pod gets one IP address from a node range. A CNI plugin gives the address, connects the pod to the network, and often enforces policy. All pods can reach all other pods by default.

## 2. Why it matters

The pod network carries all application traffic. A broken CNI stops pod start with `NetworkPluginNotReady` or leaves pods with no route. The CNI choice also decides if `NetworkPolicy` objects work at all.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **CNI** | Container Network Interface: the plugin standard for pod networking. |
| **Pod CIDR** | The IP range that a node assigns to its pods. |
| **Cluster CIDR** | The full range for all pod IPs. |
| **Overlay network** | An encapsulation network, for example VXLAN. |
| **Underlay network** | Routing on the physical network. |
| **MTU** | The maximum packet size on a link. |
| **Headless pod** | A pod with `hostNetwork: true` that uses the node IP. |

## 4. How it works

The kubelet calls the CNI plugin for each new pod. The plugin creates a network namespace, an interface pair, and an IP address. Then it adds the routes.

The plugin also writes a route to the node for each local pod. Other nodes learn the route through the routing protocol of the plugin, or through an overlay.

Each pod sees `localhost` for its own containers. East-west traffic between pods uses the pod IP and does not pass a `Service`.

The network must support the MTU of the encapsulation. A wrong MTU causes large packets to drop and small requests to succeed.

> **NOTE:** Kubernetes does not include a default CNI. A cluster installed with `kubeadm` needs a CNI plugin before pods can start.

## 5. Diagrams

```mermaid
flowchart TD
  POD1[Pod on node 1] --> V1[Virtual interface]
  V1 --> BR1[Node bridge]
  BR1 --> NET[Physical network]
  NET --> BR2[Node 2 bridge]
  BR2 --> POD2[Pod on node 2]
```

The diagram shows the path of one pod-to-pod packet across two nodes.

```mermaid
sequenceDiagram
  participant K as Kubelet
  participant C as CNI plugin
  participant N as Network
  K->>C: Add pod
  C->>N: Create interface
  C->>N: Assign IP
  C-->>K: Pod ready
  K->>K: Start container
```

The sequence shows the CNI call before the container starts.

## 6. Example

A `DaemonSet` runs the CNI agent on every node:

```yaml
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: cni-agent
  namespace: kube-system
spec:
  selector:
    matchLabels:
      k8s-app: cni-agent
  template:
    metadata:
      labels:
        k8s-app: cni-agent
    spec:
      hostNetwork: true           # Needs the node network
      tolerations:
        - operator: Exists        # Runs on all nodes
      containers:
        - name: agent
          image: ghcr.io/example/cni-agent:1.0
          securityContext:
            privileged: true      # Configures host interfaces
          volumeMounts:
            - name: cni
              mountPath: /etc/cni/net.d   # CNI config directory
      volumes:
        - name: cni
          hostPath:
            path: /etc/cni/net.d
```

## 7. Procedure

1. Do this: check the pod CIDR of a node.
   ```bash
   kubectl get node worker-1 -o jsonpath='{.spec.podCIDR}'
   ```
   Expected output:
   ```
   10.244.1.0/24
   ```
2. Do this: check the CNI pods.
   ```bash
   kubectl get pods -n kube-system -o wide | grep -i cni
   ```
3. Do this: create two test pods (changes the cluster).
   ```bash
   kubectl run a --image=busybox:1.36 --restart=Never -- sleep 3600
   kubectl run b --image=busybox:1.36 --restart=Never -- sleep 3600
   ```
4. Do this: test pod-to-pod traffic.
   ```bash
   kubectl exec a -- ping -c 2 $(kubectl get pod b -o jsonpath='{.status.podIP}')
   ```
   Expected output: two replies.
5. Do this: read the CNI config on a node.
   ```bash
   sudo ls /etc/cni/net.d && sudo cat /etc/cni/net.d/*.conflist
   ```
6. Do this: delete the test pods (changes the cluster).
   ```bash
   kubectl delete pod a b
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pod is `ContainerCreating` | The CNI plugin is not ready | Check the CNI pods and the node log. |
| Pod has no IP | The IP range is exhausted | Expand the pod CIDR. |
| Large transfers stall | MTU is too high for the overlay | Lower the MTU in the CNI config. |
| Pod-to-pod traffic fails | Missing routes or a policy | Test with `ping` and check policies. |
| Duplicate IP warnings | A stale CNI state on one node | Restart the CNI agent on that node. |

## 9. Best practices

1. Use one CNI plugin version on all nodes.
2. Size the pod CIDR for growth.
3. Check the MTU when you use an overlay.
4. Choose a CNI that supports `NetworkPolicy` if you need policy.
5. Monitor the CNI agent as a cluster component.

## 10. Related topics

- [Services](02-services.md)
- [DNS and CoreDNS](03-dns-coredns.md)
- [Network policies](05-network-policies.md)
- [Worker node components](../01-architecture/06-worker-node-components.md)

## 11. Check yourself

1. How many IP addresses does a pod get?
2. Which component calls the CNI plugin?
3. Can pods reach pods in another namespace by default?
4. What problem does a wrong MTU cause?
5. Which object type needs CNI support?

<details>
<summary>Answers</summary>

1. One.
2. The kubelet.
3. Yes, by default.
4. Large packets drop and connections stall.
5. `NetworkPolicy`.

</details>

## 12. Quick reference

```bash
kubectl get pod p -o wide                 # Pod IP and node
kubectl get node n -o jsonpath='{.spec.podCIDR}'
kubectl exec p -- ip addr                 # Interfaces in the pod
kubectl get pods -n kube-system           # CNI agents
ip route                                  # Routes on a node
```

| Range | Default example |
|-------|-----------------|
| Pod CIDR | `10.244.0.0/16` |
| Service CIDR | `10.96.0.0/12` |
| Node IP | `192.168.1.0/24` |
