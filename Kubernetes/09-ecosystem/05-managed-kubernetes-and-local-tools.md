---
title: Managed Kubernetes and local tools
section: 09-ecosystem
level: Beginner
k8s_version: 1.31
tags: [kubernetes, ecosystem, kind, minikube, managed]
status: draft
---

# Managed Kubernetes and local tools

## 1. Summary

A managed service runs the control plane for you. `kind` runs a cluster in Docker containers. `minikube` runs a single-node cluster in a driver of your choice. Use the local tools to learn and to test.

## 2. Why it matters

A local cluster gives fast, cheap practice with real Kubernetes APIs. A managed cluster removes the control plane work, so your team can focus on workloads. The choice changes what you can see and what you must operate.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Managed control plane** | A control plane that the provider operates. |
| **Node pool** | A group of nodes with the same size and labels. |
| **`kind`** | Kubernetes IN Docker: a local cluster in containers. |
| **`minikube`** | A local single-node cluster tool. |
| **Driver** | The backend for `minikube`, for example Docker. |
| **Add-on** | An optional component in `minikube`. |

## 4. How it works

A managed service gives you an API endpoint and a kubeconfig. It runs the API server, `etcd`, and the controllers. You control the node pools and the add-ons.

`kind` creates a Docker container that acts as a node. Each container runs the kubelet and the runtime, and the control plane runs as static pods.

`minikube` creates one node in a VM, a container, or on the host. It adds the control plane components and a CNI plugin.

Both tools support multiple nodes through a config file.

> **NOTE:** A local cluster does not model cloud load balancers, real block storage, or network policies unless you install the parts. `LoadBalancer` `Service` objects stay `Pending` without an extra tool.

## 5. Diagrams

```mermaid
flowchart TD
  U[Your laptop] --> K[kind cluster]
  K --> N1[Node container]
  K --> N2[Node container]
  U --> M[minikube cluster]
  M --> N3[Single node]
  U --> CLOUD[Managed cluster]
  CLOUD --> NP[Node pools]
```

The diagram shows the three ways to get a cluster from one laptop.

```mermaid
sequenceDiagram
  participant U as User
  participant C as kind
  participant D as Docker
  participant A as API server
  U->>C: kind create cluster
  C->>D: Start node containers
  D->>A: Start control plane
  A-->>U: kubeconfig context
```

The sequence shows how `kind` builds a cluster.

## 6. Example

A `kind` cluster with one control plane and two workers:

```yaml
kind: Cluster
apiVersion: kind.x-k8s.io/v1alpha4
name: practice
nodes:
  - role: control-plane        # Control plane node
  - role: worker               # Worker node
  - role: worker
networking:
  podSubnet: 10.244.0.0/16     # Pod range
  serviceSubnet: 10.96.0.0/16  # Service range
```

## 7. Procedure

1. Do this: create a `kind` cluster (changes your computer).
   ```bash
   kind create cluster --config kind.yaml
   ```
   Expected output:
   ```
   Set kubectl context to "kind-practice"
   ```
2. Do this: check the nodes.
   ```bash
   kubectl get nodes
   ```
   Expected output: three nodes in `Ready`.
3. Do this: create a second cluster for comparison.
   ```bash
   minikube start --driver=docker --kubernetes-version=v1.31.0
   ```
4. Do this: list the contexts.
   ```bash
   kubectl config get-contexts
   ```
5. Do this: switch back to `kind`.
   ```bash
   kubectl config use-context kind-practice
   ```
6. Do this: delete the cluster when you finish (changes your computer).
   ```bash
   kind delete cluster --name practice
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `docker: command not found` | No container engine | Install Docker or Podman. |
| `LoadBalancer` stays `Pending` | No cloud integration | Use `NodePort` or `port-forward`. |
| Pull rate limit error | Anonymous Docker Hub pulls | Log in or use a mirror. |
| Cluster is slow | Too little memory for the VM | Raise the memory or reduce the nodes. |
| Wrong cluster | Several contexts exist | Check `kubectl config current-context`. |

## 9. Best practices

1. Use `kind` for CI tests and `minikube` for a full add-on set.
2. Name each context clearly.
3. Delete unused local clusters.
4. Test version upgrades on a local cluster first.
5. Keep a config file for each cluster, not manual flags.

## 10. Related topics

- [What is Kubernetes](../00-overview/01-what-is-kubernetes.md)
- [Cluster big picture](../00-overview/03-cluster-big-picture.md)
- [Lab 01: first deployment](../labs/lab-01-first-deployment.md)
- [Backup and upgrade](../08-operations/04-backup-upgrade.md)

## 11. Check yourself

1. Which tool runs a cluster in Docker containers?
2. Which part of a managed cluster does the provider operate?
3. Why does a `LoadBalancer` `Service` stay `Pending` locally?
4. Which command lists the contexts?
5. How do you delete a `kind` cluster?

<details>
<summary>Answers</summary>

1. `kind`.
2. The control plane.
3. There is no cloud load balancer integration.
4. `kubectl config get-contexts`.
5. `kind delete cluster --name <name>`.

</details>

## 12. Quick reference

```bash
kind create cluster --name dev            # Create
kind get clusters                         # List
kind delete cluster --name dev            # Delete
minikube start --driver=docker            # Start
minikube addons enable ingress            # Add-on
minikube dashboard                        # Local UI
kubectl config get-contexts               # Contexts
```

| Tool | Best for |
|------|----------|
| `kind` | CI and fast tests |
| `minikube` | Learning with add-ons |
| Managed service | Production |
