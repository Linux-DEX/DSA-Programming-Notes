---
title: Observability
section: 08-operations
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, operations, observability, metrics, logging]
status: draft
---

# Observability

## 1. Summary

Observability uses metrics, logs, and traces to explain cluster behavior. Metrics show trends. Logs show one event in detail. Traces show one request across services. Kubernetes also exposes object state, which is a fourth signal.

## 2. Why it matters

A pod that restarts is easy to see. A slow service is not. Metrics show saturation before users notice. Traces find the slow hop. Without these signals, you guess during an incident.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Metric** | A number over time, for example CPU use. |
| **Counter** | A metric that only increases. |
| **Histogram** | A metric with value buckets, used for latency. |
| **Log** | A timestamped text record from a process. |
| **Trace** | A record of one request through several services. |
| **Event** | A Kubernetes object that records a state change. |
| **SLO** | A target level for a service metric. |

## 4. How it works

The kubelet and the API server expose metrics on HTTPS endpoints. `metrics-server` collects a small set for `kubectl top` and the HPA.

A full monitoring stack runs an agent on each node, for example `node-exporter`, and a collector for application metrics. Prometheus scrapes the endpoints and stores the samples.

Container logs go to files on the node. A log agent reads them and sends them to a store. `kubectl logs` reads the same files through the kubelet.

Events have a short lifetime, 60 minutes by default. Ship them to a store if you need history.

For traces, the application exports spans to a collector. The collector sends them to a trace backend.

> **NOTE:** `metrics-server` is not a long-term store. Use it for current use, and a full stack for history and alerts.

## 5. Diagrams

```mermaid
flowchart TD
  N[Node agent] --> COL[Collector]
  APP[Application metrics] --> COL
  LOG[Container logs] --> LA[Log agent]
  COL --> TSDB[(Metrics store)]
  LA --> LS[(Log store)]
  TSDB --> UI[Dashboard]
```

The diagram shows the two pipelines and the dashboard that reads them.

```mermaid
sequenceDiagram
  participant A as App
  participant C as Collector
  participant S as Store
  participant D as Dashboard
  A->>C: Export metrics
  C->>S: Write samples
  D->>S: Query range
  S-->>D: Series
```

The sequence shows one scrape and one query.

## 6. Example

A pod with standard annotations for scraping:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: api
  annotations:
    prometheus.io/scrape: "true"        # Scrape this pod
    prometheus.io/port: "8080"          # Metrics port
    prometheus.io/path: "/metrics"      # Metrics path
spec:
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
      ports:
        - name: metrics
          containerPort: 8080
      resources:
        requests:
          cpu: 100m
          memory: 128Mi
```

## 7. Procedure

1. Do this: check current pod use.
   ```bash
   kubectl top pod -A --sort-by=memory | head -5
   ```
   Expected output: the five pods with the highest memory use.
2. Do this: read recent events.
   ```bash
   kubectl get events -A --sort-by=.lastTimestamp | tail -10
   ```
3. Do this: check the metrics endpoint of the API server.
   ```bash
   kubectl get --raw='/metrics' | grep -c apiserver_request_total
   ```
4. Do this: read the log of one container.
   ```bash
   kubectl logs deploy/api --tail=50
   ```
5. Do this: check node pressure conditions.
   ```bash
   kubectl get nodes -o custom-columns=NAME:.metadata.name,MEM:.status.conditions[?(@.type=="MemoryPressure")].status
   ```
6. Do this: check the container restart count.
   ```bash
   kubectl get pods -A --sort-by='.status.containerStatuses[0].restartCount' | tail -5
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `kubectl top` is empty | `metrics-server` is missing | Install it and check its log. |
| Logs stop after a restart | The node rotates files | Read `--previous` and ship logs to a store. |
| No metrics for one pod | Wrong annotation or port | Check the port and the path. |
| Events are missing | The 60-minute window passed | Ship events to a store. |
| Alerts are noisy | Threshold is too tight | Base alerts on SLO burn rate. |

## 9. Best practices

1. Collect metrics for the cluster and the application.
2. Set alerts on symptoms that users feel.
3. Add request IDs to logs for correlation.
4. Ship logs off the node.
5. Define one SLO for each service.

## 10. Related topics

- [Troubleshooting](03-troubleshooting.md)
- [HPA, VPA, Cluster Autoscaler](../06-scheduling-scaling/04-hpa-vpa-cluster-autoscaler.md)
- [Probes and lifecycle](../02-workloads/07-probes-and-lifecycle.md)

## 11. Check yourself

1. Which signal shows a trend over time?
2. Which component serves `kubectl top`?
3. How long do events live by default?
4. Where does the kubelet find container logs?
5. Which signal follows one request across services?

<details>
<summary>Answers</summary>

1. A metric.
2. `metrics-server`.
3. 60 minutes.
4. In log files on the node.
5. A trace.

</details>

## 12. Quick reference

```bash
kubectl top nodes                       # Node use
kubectl top pods --containers           # Per container
kubectl get events --sort-by=.lastTimestamp
kubectl logs deploy/api --tail=100 -f
kubectl get pods -A -o wide             # Restarts and nodes
kubectl get --raw='/metrics' | head
```

| Signal | Tool example |
|--------|--------------|
| Metrics | Prometheus, `metrics-server` |
| Logs | Loki, Elasticsearch |
| Traces | Tempo, Jaeger |
| Events | `kubectl get events` |
