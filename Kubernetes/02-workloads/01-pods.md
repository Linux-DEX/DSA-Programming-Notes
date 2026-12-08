---
title: Pods
section: 02-workloads
level: Beginner
k8s_version: 1.31
tags: [kubernetes, workloads, pods]
status: draft
---

# Pods

## 1. Summary

A `Pod` is the smallest unit that Kubernetes schedules. It holds one or more containers with shared network and storage. Kubernetes runs pods, not containers.

## 2. Why it matters

Every workload builds on pods. A `Deployment` creates pods; a `StatefulSet` gives each pod a name. Debugging always ends at a pod. You must know the pod phases, the restart policy, and the container spec.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`Pod`** | A group of containers that share a network namespace. |
| **Sidecar** | A helper container in the same pod. |
| **Init container** | A container that runs before the app containers. |
| **Restart policy** | The rule for restarting containers: `Always`, `OnFailure`, `Never`. |
| **Phase** | The high-level state: `Pending`, `Running`, `Succeeded`, `Failed`. |
| **Static pod** | A pod that the kubelet starts from a local file. |
| **Ephemeral container** | A temporary container for debugging. |

## 4. How it works

Each pod gets one IP address and one network namespace. All containers in the pod share that IP and reach each other through `localhost`.

Containers in a pod can share volumes. A volume with the `emptyDir` type lasts as long as the pod.

The kubelet runs the init containers first, in order. Each init container must exit with code 0 before the next one starts.

Then the kubelet starts the app containers. If a container exits, the restart policy decides the next step. With `Always`, the kubelet restarts it and adds one to the restart count.

A pod has a lifecycle phase, but the phase is coarse. Use container statuses and conditions for detail.

> **NOTE:** Do not create bare pods for applications. Use a controller such as a `Deployment`, so that a failed pod is replaced.

## 5. Diagrams

```mermaid
flowchart TD
  P[Pod] --> IP[Pod IP]
  P --> V[Shared volumes]
  P --> C1[App container]
  P --> C2[Sidecar]
  C1 --> L[localhost]
  C2 --> L
```

The diagram shows that all containers share the pod network and storage.

```mermaid
sequenceDiagram
  participant K as Kubelet
  participant I as Init container
  participant M as Main container
  K->>I: Start init
  I-->>K: Exit 0
  K->>M: Start main
  M-->>K: Running
  K->>M: Restart on exit
```

The sequence shows the order of container starts in one pod.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: web
  labels:
    app: web
spec:
  restartPolicy: Always          # Default; restart failed containers
  initContainers:
    - name: prepare              # Runs before the app
      image: busybox:1.36
      command: ["sh", "-c", "echo ready > /work/state"]
      volumeMounts:
        - name: work
          mountPath: /work
  containers:
    - name: app
      image: nginx:1.27
      ports:
        - containerPort: 80
      volumeMounts:
        - name: work             # Shares data with the init container
          mountPath: /usr/share/nginx/html
  volumes:
    - name: work
      emptyDir: {}               # Lives as long as the pod
```

## 7. Procedure

1. Do this: create the pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
   Expected output:
   ```
   pod/web created
   ```
2. Do this: check the phase and the IP.
   ```bash
   kubectl get pod web -o wide
   ```
3. Do this: show the init container result.
   ```bash
   kubectl logs web -c prepare
   ```
4. Do this: open a shell in the running container.
   ```bash
   kubectl exec -it web -- sh
   ```
5. Do this: read the events for a failing pod.
   ```bash
   kubectl describe pod web | tail -10
   ```
6. Do this: delete the pod (changes the cluster).
   ```bash
   kubectl delete pod web
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Pending` | No node fits or no volume is ready | Read the `FailedScheduling` event. |
| `ImagePullBackOff` | Wrong image or private registry | Check the image name and the pull `Secret`. |
| `CrashLoopBackOff` | The container exits at start | Read `kubectl logs` and the previous log. |
| `RunContainerError` | Bad command or missing permission | Read the event text. |
| Init container stuck | A dependency is not ready | Check the init container log. |
| Pod evicted | Node pressure | Reduce the requests or free node space. |

## 9. Best practices

1. Set resource requests and limits.
2. Use a controller for application pods.
3. Keep one process in each container.
4. Use init containers for setup, not for long jobs.
5. Add readiness and liveness probes.

## 10. Related topics

- [Probes and lifecycle](07-probes-and-lifecycle.md)
- [Deployments](03-deployments.md)
- [Volumes](../05-storage/01-volumes.md)
- [Resource requests and limits](../03-configuration/03-resources-requests-limits.md)

## 11. Check yourself

1. How many IP addresses does a pod have?
2. When does an init container run?
3. Which restart policy keeps an app running?
4. What is the difference between a bare pod and a managed pod?
5. Which command shows the previous container log?

<details>
<summary>Answers</summary>

1. One.
2. Before the app containers, in order.
3. `Always`.
4. A controller replaces a failed managed pod; a bare pod stays failed.
5. `kubectl logs pod --previous`.

</details>

## 12. Quick reference

```bash
kubectl run nginx --image=nginx:1.27      # Quick pod (changes the cluster)
kubectl get pods -o wide                  # List with IP and node
kubectl logs pod -c container             # One container log
kubectl logs pod --previous               # Last crashed log
kubectl exec -it pod -- sh                # Shell
kubectl port-forward pod 8080:80          # Local access
kubectl delete pod pod                    # Remove (changes the cluster)
```

| Field | Meaning |
|-------|---------|
| `spec.containers[]` | App containers |
| `spec.initContainers[]` | Setup containers |
| `spec.restartPolicy` | Restart rule |
| `spec.volumes[]` | Pod volumes |
| `spec.nodeSelector` | Node restriction |
