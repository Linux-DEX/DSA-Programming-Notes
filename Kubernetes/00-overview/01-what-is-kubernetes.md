---
title: What is Kubernetes
section: 00-overview
level: Beginner
k8s_version: 1.31
tags: [kubernetes, introduction, orchestration]
status: draft
---

# What is Kubernetes

## 1. Summary

Kubernetes is an open-source system that runs containers on many machines. You declare the state that you want, and Kubernetes keeps that state. It restarts failed containers, moves pods, and connects services.

## 2. Why it matters

A single server cannot hold a large application. Kubernetes spreads the application across many nodes. It also replaces a failed container without a person. The declared state is easy to review, version, and repeat. This makes the platform consistent from development to production.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Cluster** | A set of nodes that one control plane manages. |
| **Node** | A machine that runs pods. |
| **`Pod`** | One or more containers with shared network and storage. |
| **Control plane** | The components that store state and make decisions. |
| **Manifest** | A YAML or JSON file that declares objects. |
| **Desired state** | The state that you declare in a manifest. |
| **Controller** | A loop that corrects the actual state to match the desired state. |

## 4. How it works

You send a manifest to the API server. The API server saves the object in `etcd`.

A controller reads the object and creates the child objects. For example, a `Deployment` creates a `ReplicaSet`, and the `ReplicaSet` creates pods.

The scheduler assigns each new pod to a node. The kubelet on that node starts the containers. The kubelet reports the pod status to the API server.

If a container stops, the kubelet or the controller replaces it. The loop continues until the actual state matches the desired state.

> **NOTE:** Kubernetes is a platform, not a container runtime. It uses a runtime such as `containerd` or `CRI-O`.

## 5. Diagrams

```mermaid
flowchart TD
  U[Manifest] --> API[API server]
  API --> ETCD[(etcd)]
  CTRL[Controllers] --> API
  SCH[Scheduler] --> API
  API --> KL[Kubelet]
  KL --> RT[Container runtime]
  RT --> POD[Pods]
```

The diagram shows the path from a manifest to a running pod.

```mermaid
sequenceDiagram
  participant Dev as Developer
  participant API as API server
  participant C as Controller
  participant S as Scheduler
  participant K as Kubelet
  Dev->>API: kubectl apply
  API->>API: Save object
  C->>API: Create Pod
  S->>API: Bind Pod to node
  K->>K: Start containers
  K->>API: Report Running
```

The sequence shows which component acts at each step.

## 6. Example

```yaml
apiVersion: apps/v1          # Stable Deployment API
kind: Deployment            # Workload type
metadata:
  name: web                 # Object name in the namespace
spec:
  replicas: 3               # Desired number of pods
  selector:
    matchLabels:
      app: web              # Must match the pod labels below
  template:
    metadata:
      labels:
        app: web            # Label that the selector matches
    spec:
      containers:
        - name: nginx       # Container name
          image: nginx:1.27 # Image and tag
          ports:
            - containerPort: 80  # Port that the container opens
```

## 7. Procedure

1. Do this: apply the manifest (changes the cluster).
   ```bash
   kubectl apply -f deployment.yaml
   ```
   Expected output:
   ```
   deployment.apps/web created
   ```
2. Do this: check the deployment.
   ```bash
   kubectl get deployment web
   ```
   Expected output:
   ```
   NAME   READY   UP-TO-DATE   AVAILABLE   AGE
   web    3/3     3            3           12s
   ```
3. Do this: list the pods with their node.
   ```bash
   kubectl get pods -l app=web -o wide
   ```
4. Do this: delete the deployment (changes the cluster).
   ```bash
   kubectl delete -f deployment.yaml
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `kubectl` cannot reach the server | Wrong context or kubeconfig | Run `kubectl config current-context` and check the file. |
| Pod stays in `Pending` | No node has free resources | Check node capacity and requests. |
| Pod is `CrashLoopBackOff` | The container exits with an error | Read the logs with `kubectl logs`. |
| Deployment shows `0/3` ready | The image cannot start | Describe the pod and read the events. |

## 9. Best practices

1. Store every manifest in version control.
2. Declare resource requests for each container.
3. Use one namespace for each environment.
4. Use labels that describe the application.
5. Apply manifests with `kubectl apply`, not `kubectl create`.

## 10. Related topics

- [Container basics](02-container-basics.md)
- [Cluster big picture](03-cluster-big-picture.md)
- [Control plane](../01-architecture/01-control-plane.md)
- [Pods](../02-workloads/01-pods.md)

## 11. Check yourself

1. What is the desired state?
2. Which component stores cluster state?
3. Which component assigns a pod to a node?
4. Which component starts the container on the node?
5. What does a controller do?

<details>
<summary>Answers</summary>

1. The state that you declare in a manifest.
2. `etcd`.
3. The scheduler.
4. The kubelet.
5. It compares the actual state with the desired state and corrects the difference.

</details>

## 12. Quick reference

```bash
kubectl version --client          # Client version
kubectl cluster-info              # Endpoint of the control plane
kubectl get nodes                 # List nodes
kubectl get pods -A               # Pods in all namespaces
kubectl apply -f file.yaml        # Declare objects (changes the cluster)
kubectl explain deployment.spec   # Field documentation
```

| Field | Meaning |
|-------|---------|
| `apiVersion` | API group and version |
| `kind` | Object type |
| `metadata.name` | Object name |
| `spec` | Desired state |
| `status` | Actual state |
