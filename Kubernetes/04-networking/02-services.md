---
title: Services
section: 04-networking
level: Beginner
k8s_version: 1.31
tags: [kubernetes, networking, services]
status: draft
---

# Services

## 1. Summary

A `Service` gives one stable IP address and DNS name to a set of pods. Pod IPs change; the `Service` IP does not. A selector links the `Service` to its pods.

## 2. Why it matters

Clients must not track pod IPs. A `Service` also spreads traffic across replicas and hides pod restarts. The four types decide how a client reaches the pods: inside the cluster, on each node, or from outside.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`ClusterIP`** | The default type; reachable only inside the cluster. |
| **`NodePort`** | Opens a port on every node. |
| **`LoadBalancer`** | Asks the cloud for an external load balancer. |
| **`ExternalName`** | A DNS alias to an external name. |
| **Endpoint** | A pod IP and port that the `Service` routes to. |
| **`EndpointSlice`** | The versioned list of endpoints for a `Service`. |
| **Session affinity** | A rule that sends one client to one pod. |

## 4. How it works

The `Service` gets a virtual IP from the service CIDR. `kube-proxy` writes node rules that send traffic from that IP to one endpoint.

Pods that match the selector and pass their readiness probe become endpoints. The endpoint controller writes `EndpointSlice` objects.

`kube-proxy` watches the slices and updates the rules. A new ready pod receives traffic within seconds.

A `NodePort` opens one port in the range 30000 to 32767 on every node. A `LoadBalancer` adds a cloud load balancer in front of that port.

Traffic reaches a pod through the node rules, not through a process on the pod.

> **NOTE:** A `LoadBalancer` needs a cloud provider integration or a tool such as MetalLB. On a local cluster, use `NodePort` or `kubectl port-forward`.

## 5. Diagrams

```mermaid
flowchart TD
  C[Client] --> VIP[Service IP]
  VIP --> E1[Endpoint pod 1]
  VIP --> E2[Endpoint pod 2]
  VIP --> E3[Endpoint pod 3]
  SEL[Selector app=web] --> E1
```

The diagram shows one virtual IP in front of three ready pods.

```mermaid
sequenceDiagram
  participant P as Pod
  participant A as API server
  participant EC as Endpoint controller
  participant KP as kube-proxy
  P->>A: Ready
  A->>EC: Pod change
  EC->>A: Write EndpointSlice
  A->>KP: Watch update
  KP->>KP: Update rules
```

The sequence shows how a new ready pod joins a `Service`.

## 6. Example

```yaml
apiVersion: v1
kind: Service
metadata:
  name: web
spec:
  type: ClusterIP              # Cluster-only address
  selector:
    app: web                   # Matches the pod labels
  ports:
    - name: http
      port: 80                 # Service port
      targetPort: 8080         # Container port
      protocol: TCP
---
apiVersion: v1
kind: Service
metadata:
  name: web-node
spec:
  type: NodePort
  selector:
    app: web
  ports:
    - port: 80
      targetPort: 8080
      nodePort: 30080          # Fixed node port
```

## 7. Procedure

1. Do this: create the `Service` (changes the cluster).
   ```bash
   kubectl apply -f service.yaml
   ```
   Expected output:
   ```
   service/web created
   ```
2. Do this: check the cluster IP.
   ```bash
   kubectl get svc web
   ```
   Expected output:
   ```
   NAME   TYPE        CLUSTER-IP      PORT(S)   AGE
   web    ClusterIP   10.96.143.201   80/TCP    5s
   ```
3. Do this: check the endpoints.
   ```bash
   kubectl get endpointslice -l kubernetes.io/service-name=web
   ```
   Expected output: `ENDPOINTS` lists three pod IPs.
4. Do this: test access from inside the cluster.
   ```bash
   kubectl run curl --rm -it --image=curlimages/curl:8.10.1 --restart=Never -- \
     curl -s -o /dev/null -w "%{http_code}\n" http://web
   ```
   Expected output:
   ```
   200
   ```
5. Do this: forward a local port for testing.
   ```bash
   kubectl port-forward svc/web 8080:80
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Service` has no endpoints | Selector does not match labels | Compare the selector with the pod labels. |
| Endpoints exist but calls fail | `targetPort` is wrong | Check the port that the container listens on. |
| `Pending` external IP | No load balancer integration | Install a provider or use `NodePort`. |
| Sticky sessions fail | Session affinity is not set | Add `sessionAffinity: ClientIP`. |
| `Connection refused` on `NodePort` | The node firewall blocks the range | Open the node port range. |

## 9. Best practices

1. Use a named `port` in each `Service`.
2. Set `targetPort` to the container port, not the `Service` port.
3. Prefer `ClusterIP` and an `Ingress` for web traffic.
4. Check endpoints before you debug the application.
5. Keep readiness probes accurate, because they control membership.

## 10. Related topics

- [DNS and CoreDNS](03-dns-coredns.md)
- [Ingress and Gateway API](04-ingress-gateway-api.md)
- [Network policies](05-network-policies.md)
- [Probes and lifecycle](../02-workloads/07-probes-and-lifecycle.md)

## 11. Check yourself

1. What links a `Service` to pods?
2. Which `Service` type opens a port on every node?
3. Which object holds the current endpoints?
4. Why do pod IPs change but the `Service` IP does not?
5. Which probe state removes a pod from the endpoints?

<details>
<summary>Answers</summary>

1. A label selector.
2. `NodePort`.
3. `EndpointSlice`.
4. The `Service` IP is virtual and stable; pods come and go.
5. A failing readiness probe.

</details>

## 12. Quick reference

```bash
kubectl get svc                          # List services
kubectl describe svc web                 # Selector and endpoints
kubectl get endpointslice                # Endpoints
kubectl expose deploy web --port=80 --target-port=8080  # Create
kubectl port-forward svc/web 8080:80     # Local test
kubectl get svc web -o yaml              # Full spec
```

| Type | Reachable from |
|------|----------------|
| `ClusterIP` | Inside the cluster |
| `NodePort` | Any node IP and the node port |
| `LoadBalancer` | External load balancer |
| `ExternalName` | DNS alias only |
