---
title: Service mesh
section: 09-ecosystem
level: Advanced
k8s_version: 1.31
tags: [kubernetes, ecosystem, servicemesh, istio]
status: draft
---

# Service mesh

## 1. Summary

A service mesh adds a proxy to each pod and a control plane to manage it. The mesh moves traffic control, security, and telemetry out of the application. Mutual TLS between pods is the most common reason to adopt one.

## 2. Why it matters

Many applications need retries, timeouts, traffic splitting, and encryption between services. Writing this logic in each language duplicates work. A mesh applies the rules at the platform level, so all services get the same behavior.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Data plane** | The proxies that carry the traffic. |
| **Control plane** | The component that configures the proxies. |
| **Sidecar** | A proxy container in the pod. |
| **Ambient mode** | A mode without a per-pod proxy (newer approach). |
| **mTLS** | Mutual TLS between workloads. |
| **VirtualService** | An Istio routing rule. |
| **AuthorizationPolicy** | An Istio access rule for workloads. |

## 4. How it works

The control plane injects a proxy into each pod, or configures a node-level proxy in ambient mode. It sends the current routing and security rules to every proxy.

The proxy intercepts the pod traffic. It applies the rules, collects metrics, and writes a span for each request.

The mesh identifies each workload from its `ServiceAccount`. The control plane issues certificates to the proxies, so one workload can verify another.

A routing rule can split traffic between versions. This enables a canary release without a change to the application.

> **WARNING:** A mesh adds latency and a new failure mode. A broken control plane can block new proxy configuration, and a bad rule can drop traffic.

> **NOTE:** Istio changes quickly. The API versions and the mode names depend on the version. Check the installed CRDs.

## 5. Diagrams

```mermaid
flowchart TD
  CP[Control plane] --> P1[Proxy in pod A]
  CP --> P2[Proxy in pod B]
  APP1[App A] --> P1
  P1 -->|mTLS| P2
  P2 --> APP2[App B]
```

The diagram shows that all traffic passes through a proxy pair.

```mermaid
sequenceDiagram
  participant A as App A
  participant PA as Proxy A
  participant PB as Proxy B
  participant B as App B
  A->>PA: HTTP request
  PA->>PB: mTLS request
  PB->>B: Plain request
  B-->>A: Response
```

The sequence shows encryption between the two proxies.

## 6. Example

A canary route in Istio:

```yaml
apiVersion: networking.istio.io/v1
kind: VirtualService
metadata:
  name: web
spec:
  hosts:
    - web
  http:
    - route:
        - destination:
            host: web
            subset: v1
          weight: 90              # Most traffic to v1
        - destination:
            host: web
            subset: v2
          weight: 10              # Canary traffic to v2
      retries:
        attempts: 2
        perTryTimeout: 2s
```

## 7. Procedure

1. Do this: check the control plane pods.
   ```bash
   kubectl get pods -n istio-system
   ```
   Expected output: `istiod` in `Running`.
2. Do this: check the sidecar in a pod.
   ```bash
   kubectl get pod api -o jsonpath='{.spec.containers[*].name}'
   ```
   Expected output includes `istio-proxy`.
3. Do this: create the routing rule (changes the cluster).
   ```bash
   kubectl apply -f virtualservice.yaml
   ```
4. Do this: check the rule status.
   ```bash
   kubectl get virtualservice web
   ```
5. Do this: check the proxy configuration for one pod.
   ```bash
   istioctl proxy-status
   ```
   Expected output: `SYNCED` for each proxy.
6. Do this: inspect the certificate chain.
   ```bash
   istioctl proxy-config secret deploy/api
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pod has no sidecar | Namespace has no injection label | Label the namespace and restart the pod. |
| Proxy is `NOT SENT` | Control plane cannot reach the proxy | Check the network and the proxy log. |
| All traffic returns `503` | A route points to a missing subset | Check the `DestinationRule` and the labels. |
| Extra latency after adoption | The proxy is on the request path | Tune resources and test the rules. |
| Certificate errors | Clock skew or expired roots | Check node time and the CA. |

## 9. Best practices

1. Adopt the mesh for a real need, not by default.
2. Start with mTLS in permissive mode, then enforce.
3. Set resource requests for the proxy.
4. Test routing rules in one namespace first.
5. Monitor proxy latency and error rates.

## 10. Related topics

- [Network policies](../04-networking/05-network-policies.md)
- [Services](../04-networking/02-services.md)
- [Observability](../08-operations/02-observability.md)
- [Ingress and Gateway API](../04-networking/04-ingress-gateway-api.md)

## 11. Check yourself

1. Which part carries the traffic?
2. Which identity does the mesh use for each workload?
3. What does a traffic weight do?
4. Why does a mesh add latency?
5. Which mode works without a sidecar?

<details>
<summary>Answers</summary>

1. The data plane proxies.
2. The `ServiceAccount`.
3. It splits traffic between versions.
4. Every request passes through a proxy.
5. Ambient mode.

</details>

## 12. Quick reference

```bash
kubectl get pods -n istio-system           # Control plane
istioctl proxy-status                      # Sync state
istioctl proxy-config routes deploy/api    # Routes
istioctl analyze                           # Config checks
kubectl get virtualservice,destinationrule # Routing objects
kubectl get authorizationpolicy -A         # Access rules
```
