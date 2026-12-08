---
title: HPA, VPA, Cluster Autoscaler
section: 06-scheduling-scaling
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, autoscaling, hpa, vpa]
status: draft
---

# HPA, VPA, Cluster Autoscaler

## 1. Summary

The `HorizontalPodAutoscaler` changes the replica count from a metric. The `VerticalPodAutoscaler` changes the resource requests. The Cluster Autoscaler adds and removes nodes. Each tool scales a different layer.

## 2. Why it matters

A fixed replica count wastes money at night and fails at peak. Autoscaling keeps capacity near demand. Each tool needs metrics and correct requests; without them, scaling oscillates or does nothing.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **HPA** | `HorizontalPodAutoscaler`: changes replicas. |
| **VPA** | `VerticalPodAutoscaler`: changes requests and limits. |
| **Cluster Autoscaler** | Adds or removes nodes in a node pool. |
| **Metrics Server** | Supplies CPU and memory metrics to the HPA. |
| **Custom metric** | A metric from an adapter, for example requests per second. |
| **Stabilization window** | The time that prevents quick scale-down. |
| **Target utilization** | The metric level that the HPA keeps. |

## 4. How it works

The HPA controller reads metrics every 15 seconds by default. It computes the desired replicas as the current replicas times the ratio of current to target metric.

It applies the result inside `minReplicas` and `maxReplicas`. It then writes the new count to the scale subresource.

Scale-up is immediate. Scale-down waits for the stabilization window, five minutes by default, so that a short dip does not remove pods.

The VPA reads historical use and recommends or sets new requests. In `Auto` mode it restarts pods when it changes the requests. Update mode `Off` only gives recommendations.

The Cluster Autoscaler watches for pods that cannot be scheduled. It adds a node when a new node would fit the pod. It removes a node when its pods can move elsewhere.

> **WARNING:** Do not run HPA and VPA on the same CPU or memory metric. They fight, and the pod restarts often.

> **NOTE:** The HPA needs Metrics Server installed. Custom metrics need an adapter such as Prometheus Adapter.

## 5. Diagrams

```mermaid
flowchart TD
  M[Metrics Server] --> HPA[HPA controller]
  HPA --> RS[Deployment replicas]
  RS --> P[Pods]
  P --> M
  P --> CA[Cluster Autoscaler]
  CA --> N[Node pool]
```

The diagram shows the metric loop and the node loop.

```mermaid
sequenceDiagram
  participant H as HPA
  participant MS as Metrics
  participant D as Deployment
  participant CA as Autoscaler
  H->>MS: Read CPU use
  MS-->>H: 80 percent
  H->>D: Set replicas 6
  D->>D: Pods pending
  CA->>CA: Add node
```

The sequence shows pod scaling followed by node scaling.

## 6. Example

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: web
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: web                  # Target workload
  minReplicas: 2               # Lower bound
  maxReplicas: 10              # Upper bound
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization    # Percent of the request
          averageUtilization: 70
  behavior:
    scaleDown:
      stabilizationWindowSeconds: 300   # Wait 5 minutes before scale-down
      policies:
        - type: Percent
          value: 50
          periodSeconds: 60
```

## 7. Procedure

1. Do this: check Metrics Server.
   ```bash
   kubectl get apiservice v1beta1.metrics.k8s.io
   ```
   Expected output: `True` in the `AVAILABLE` column.
2. Do this: check live metrics.
   ```bash
   kubectl top pods
   ```
3. Do this: create the HPA (changes the cluster).
   ```bash
   kubectl apply -f hpa.yaml
   ```
   Expected output:
   ```
   horizontalpodautoscaler.autoscaling/web created
   ```
4. Do this: check the target and the current values.
   ```bash
   kubectl get hpa web
   ```
   Expected output:
   ```
   NAME   REFERENCE         TARGETS   MINPODS   MAXPODS   REPLICAS
   web    Deployment/web    12%/70%   2         10        2
   ```
5. Do this: read the scaling events.
   ```bash
   kubectl describe hpa web | grep -A5 Events
   ```
6. Do this: generate load in a test cluster (changes the cluster).
   ```bash
   kubectl run load --image=busybox:1.36 --restart=Never -- \
     sh -c "while true; do wget -q -O- http://web; done"
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `TARGETS` shows `<unknown>` | Metrics Server is missing or down | Install it and check the logs. |
| HPA does not scale | No resource requests on the pods | Add requests. |
| Replicas oscillate | No stabilization window | Add a `behavior` block. |
| Pods stay `Pending` after scale-up | Node capacity is full | Enable the Cluster Autoscaler. |
| VPA restarts pods often | Mode `Auto` with changeable load | Use `Initial` or `Off`. |

## 9. Best practices

1. Set resource requests before you add an HPA.
2. Use a stabilization window for scale-down.
3. Scale on a custom metric for request-driven services.
4. Use one autoscaler for each metric type.
5. Pair the HPA with node autoscaling.

## 10. Related topics

- [Resource requests and limits](../03-configuration/03-resources-requests-limits.md)
- [Topology and priority](03-topology-priority.md)
- [Observability](../08-operations/02-observability.md)

## 11. Check yourself

1. Which layer does the HPA scale?
2. Which component supplies CPU metrics to the HPA?
3. What is the default scale-down stabilization window?
4. Why do HPA and VPA conflict on CPU?
5. When does the Cluster Autoscaler add a node?

<details>
<summary>Answers</summary>

1. The replica count.
2. Metrics Server.
3. Five minutes.
4. Both change CPU capacity, so they keep correcting each other.
5. When a pending pod would fit on a new node.

</details>

## 12. Quick reference

```bash
kubectl get hpa                           # All autoscalers
kubectl describe hpa web                  # Events and metrics
kubectl top pods                          # Live use
kubectl get vpa -A                        # Vertical autoscalers
kubectl get nodes -w                      # Node changes
kubectl autoscale deploy web --min=2 --max=10 --cpu-percent=70
```

| Object | Scales |
|--------|--------|
| `HorizontalPodAutoscaler` | Pod count |
| `VerticalPodAutoscaler` | Pod requests |
| Cluster Autoscaler | Node count |
| `PodDisruptionBudget` | Eviction limit |
