---
title: Ingress and Gateway API
section: 04-networking
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, networking, ingress, gateway]
status: draft
---

# Ingress and Gateway API

## 1. Summary

An `Ingress` routes HTTP and HTTPS traffic from outside the cluster to `Service` objects. A controller does the routing. The Gateway API is a newer set of resources with the same purpose and more features.

## 2. Why it matters

A `LoadBalancer` `Service` needs one external IP for each application. An `Ingress` shares one entry point for many hosts and paths. It also holds the TLS configuration, so certificates are in one place.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Ingress controller** | The proxy that implements `Ingress` rules. |
| **Ingress class** | The field that selects a controller. |
| **Host rule** | A rule that matches a DNS name. |
| **Path type** | `Prefix`, `Exact`, or `ImplementationSpecific`. |
| **`Gateway`** | A Gateway API object that defines a listener. |
| **`HTTPRoute`** | A Gateway API object with routing rules. |
| **TLS secret** | A `kubernetes.io/tls` `Secret` with a certificate. |

## 4. How it works

You create an `Ingress` object with rules. The controller watches the object, reads the rules, and updates its proxy configuration.

The controller sends the request to the `Service` that the rule names. The `Service` then sends it to a ready pod.

The `ingressClassName` field selects a controller when several are installed. Without a class, many controllers ignore the object.

The Gateway API splits the work. A platform team creates a `Gateway` with listeners and TLS. An application team creates an `HTTPRoute` that attaches to the `Gateway` with a label.

> **NOTE:** An `Ingress` object does nothing without a controller. Install one, for example `ingress-nginx` or a cloud provider controller.

> **NOTE:** The Gateway API resources are not part of the core API. Install the Gateway API CRDs first.

## 5. Diagrams

```mermaid
flowchart TD
  C[Browser] --> LB[External load balancer]
  LB --> IC[Ingress controller]
  IC --> S1[Service A]
  IC --> S2[Service B]
  S1 --> P1[Pods A]
  S2 --> P2[Pods B]
```

The diagram shows one entry point in front of two applications.

```mermaid
sequenceDiagram
  participant U as User
  participant IC as Controller
  participant S as Service
  participant P as Pod
  U->>IC: GET https://shop.example.com/api
  IC->>IC: Match host and path
  IC->>S: Forward to api:80
  S->>P: Route to ready pod
  P-->>U: 200 OK
```

The sequence shows one request through the routing chain.

## 6. Example

```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: shop
  annotations:
    nginx.ingress.kubernetes.io/rewrite-target: /   # Controller-specific
spec:
  ingressClassName: nginx          # Selects the controller
  tls:
    - hosts:
        - shop.example.com
      secretName: shop-tls         # kubernetes.io/tls Secret
  rules:
    - host: shop.example.com
      http:
        paths:
          - path: /api
            pathType: Prefix       # Matches /api and below
            backend:
              service:
                name: api
                port:
                  number: 80
          - path: /
            pathType: Prefix
            backend:
              service:
                name: web
                port:
                  number: 80
```

## 7. Procedure

1. Do this: check for an ingress controller.
   ```bash
   kubectl get pods -A | grep -i ingress
   ```
   Expected output: a controller pod in `Running`.
2. Do this: create the TLS `Secret` (changes the cluster).
   ```bash
   kubectl create secret tls shop-tls --cert=tls.crt --key=tls.key
   ```
3. Do this: apply the `Ingress` (changes the cluster).
   ```bash
   kubectl apply -f ingress.yaml
   ```
   Expected output:
   ```
   ingress.networking.k8s.io/shop created
   ```
4. Do this: read the assigned address.
   ```bash
   kubectl get ingress shop
   ```
   Expected output: an `ADDRESS` value after the controller reconciles.
5. Do this: test the host with `curl`.
   ```bash
   curl -H "Host: shop.example.com" http://<ADDRESS>/api
   ```
6. Do this: list `Gateway` objects if the CRDs are installed.
   ```bash
   kubectl get gatewayclass,gateway,httproute -A
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `ADDRESS` is empty | No controller or wrong class | Install a controller and check `ingressClassName`. |
| `404` from the controller | Path or host does not match | Check the rule and the `pathType`. |
| `503` from the controller | The backend has no ready endpoints | Check the `Service` endpoints. |
| TLS does not work | Missing or invalid certificate | Check the `Secret` type and the host name. |
| Rules are ignored | Another controller owns the class | Set the correct class name. |

## 9. Best practices

1. Use one controller for the whole cluster.
2. Set `ingressClassName` on every object.
3. Use `Prefix` path types, unless you need an exact match.
4. Terminate TLS at the controller and redirect HTTP to HTTPS.
5. For new platforms, evaluate the Gateway API instead of annotations.

## 10. Related topics

- [Services](02-services.md)
- [DNS and CoreDNS](03-dns-coredns.md)
- [Network policies](05-network-policies.md)
- [Service mesh](../09-ecosystem/04-service-mesh.md)

## 11. Check yourself

1. Which component implements an `Ingress` rule?
2. Which field selects the controller?
3. What does `pathType: Prefix` match?
4. Which `Secret` type holds a certificate?
5. Which Gateway API object holds the routing rules?

<details>
<summary>Answers</summary>

1. The ingress controller.
2. `spec.ingressClassName`.
3. The path and every path below it.
4. `kubernetes.io/tls`.
5. `HTTPRoute`.

</details>

## 12. Quick reference

```bash
kubectl get ingress                       # List routes
kubectl describe ingress shop             # Rules and events
kubectl get ingressclass                  # Installed classes
kubectl get svc -n ingress-nginx          # Controller service
kubectl get gateway,httproute -A          # Gateway API objects
kubectl create secret tls name --cert=c --key=k  # TLS secret
```

| Resource | Purpose |
|----------|---------|
| `Ingress` | HTTP routing rules |
| `IngressClass` | Controller selection |
| `GatewayClass` | Gateway implementation |
| `Gateway` | Listeners and TLS |
| `HTTPRoute` | Host and path rules |
