---
title: Resource requests and limits
section: 03-configuration
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, configuration, resources, qos]
status: draft
---

# Resource requests and limits

## 1. Summary

A request is the resource amount that the scheduler reserves for a container. A limit is the maximum that the container can use. The kubelet enforces CPU and memory limits, and the values also set the QoS class.

## 2. Why it matters

Requests decide if a pod fits on a node. Limits decide if a pod can hurt its neighbours. Wrong values cause `Pending` pods, `OOMKilled` containers, or CPU throttling. These are the most common production problems.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Request** | The amount reserved for scheduling. |
| **Limit** | The maximum that the container can use. |
| **QoS class** | `Guaranteed`, `Burstable`, or `BestEffort`. |
| **CPU throttling** | The slowdown when a container reaches its CPU limit. |
| **`OOMKilled`** | The state of a container that the kernel killed for memory. |
| **`LimitRange`** | A namespace default and maximum. |
| **`ResourceQuota`** | A namespace total limit. |

## 4. How it works

The scheduler sums the requests of all pods on a node. A new pod fits only if the node has enough free request capacity.

CPU is a compressible resource. At the limit, the kernel throttles the container; the container keeps running, more slowly.

Memory is not compressible. When a container passes its memory limit, the kernel kills the process. The container restarts and shows `OOMKilled`.

The QoS class comes from the values:

- `Guaranteed`: requests equal limits for CPU and memory in every container.
- `Burstable`: some requests or limits are set, but they are not equal.
- `BestEffort`: no requests and no limits.

Under node pressure, the kubelet evicts `BestEffort` pods first and `Guaranteed` pods last.

> **NOTE:** A CPU limit causes throttling even when the node has free CPU. Many teams set CPU requests and leave the CPU limit unset.

## 5. Diagrams

```mermaid
flowchart TD
  RS[Requests] --> SCH[Scheduler fit]
  LIM[Limits] --> CPU[CPU throttle]
  LIM --> MEM[OOM kill]
  SCH --> QOS[QoS class]
  QOS --> EV[Eviction order]
```

The diagram shows that requests control placement and limits control runtime behavior.

```mermaid
sequenceDiagram
  participant P as Pod
  participant K as Kubelet
  participant N as Kernel
  P->>K: Use more memory
  K->>N: Watch limit
  N-->>P: Kill process
  K->>P: Restart container
  P-->>K: OOMKilled state
```

The sequence shows what happens when a container passes its memory limit.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: api
spec:
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
      resources:
        requests:
          cpu: 250m          # 0.25 CPU core reserved
          memory: 256Mi      # Reserved memory
        limits:
          cpu: "1"           # Maximum one core
          memory: 512Mi      # Kill above this value
---
apiVersion: v1
kind: LimitRange
metadata:
  name: defaults
spec:
  limits:
    - type: Container
      default:               # Used when no limit is set
        cpu: 500m
        memory: 512Mi
      defaultRequest:        # Used when no request is set
        cpu: 100m
        memory: 128Mi
```

## 7. Procedure

1. Do this: create the pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
2. Do this: check the QoS class.
   ```bash
   kubectl get pod api -o jsonpath='{.status.qosClass}'
   ```
   Expected output:
   ```
   Burstable
   ```
3. Do this: measure the current use.
   ```bash
   kubectl top pod api
   ```
   Expected output:
   ```
   NAME   CPU(cores)   MEMORY(bytes)
   api    12m          180Mi
   ```
4. Do this: check node capacity and allocation.
   ```bash
   kubectl describe node worker-1 | grep -A6 "Allocated resources"
   ```
5. Do this: find a container that the kernel killed.
   ```bash
   kubectl get pod api -o jsonpath='{.status.containerStatuses[0].lastState.terminated.reason}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `OOMKilled` | Memory limit is too low | Raise the limit or fix the leak. |
| Pod is slow under load | CPU limit is too low | Raise the limit or remove it. |
| Pod stays `Pending` | Requests are larger than free capacity | Lower requests or add a node. |
| All pods are `BestEffort` | No values set | Add requests and limits. |
| `LimitRange` rejects a pod | A value is above the maximum | Lower the value. |

## 9. Best practices

1. Set a request for every container.
2. Set memory requests close to real use.
3. Leave the CPU limit unset when latency matters.
4. Use a `LimitRange` to stop empty values.
5. Use a `ResourceQuota` for each namespace.

## 10. Related topics

- [Namespaces, labels, annotations](04-namespaces-labels-annotations.md)
- [HPA, VPA, Cluster Autoscaler](../06-scheduling-scaling/04-hpa-vpa-cluster-autoscaler.md)
- [Scheduling flow](../06-scheduling-scaling/01-scheduling-flow.md)
- [Troubleshooting](../08-operations/03-troubleshooting.md)

## 11. Check yourself

1. Which value does the scheduler use?
2. What does the kernel do at a memory limit?
3. What does the kernel do at a CPU limit?
4. Which QoS class needs requests equal to limits?
5. Which class is evicted first?

<details>
<summary>Answers</summary>

1. The request.
2. It kills the process.
3. It throttles the container.
4. `Guaranteed`.
5. `BestEffort`.

</details>

## 12. Quick reference

```bash
kubectl top pod                         # Live use
kubectl top node                        # Node use
kubectl describe node n | grep -A6 Allocated
kubectl get pod p -o jsonpath='{.status.qosClass}'
kubectl get limitrange -A               # Defaults
kubectl get resourcequota -A            # Namespace totals
```

| Value | Unit example |
|-------|--------------|
| CPU | `100m` is 0.1 core |
| Memory | `128Mi` is 134 MB |
| Ephemeral storage | `1Gi` |
| Huge pages | `2Mi` |
