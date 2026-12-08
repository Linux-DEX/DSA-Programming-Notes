---
title: DNS and CoreDNS
section: 04-networking
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, networking, dns, coredns]
status: draft
---

# DNS and CoreDNS

## 1. Summary

CoreDNS provides DNS for the cluster. A `Service` gets a name in the form `<service>.<namespace>.svc.cluster.local`. Pods use this name instead of an IP address.

## 2. Why it matters

Service discovery depends on DNS. A broken CoreDNS stops most applications even when the pods are healthy. A wrong name or a missing search domain causes slow lookups and timeouts.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **CoreDNS** | The cluster DNS server, a `Deployment` in `kube-system`. |
| **Cluster domain** | The suffix `cluster.local` by default. |
| **Search domain** | The suffixes that a pod tries for a short name. |
| **`ndots`** | The threshold that decides when a name is tried as absolute. |
| **Headless `Service`** | A `Service` that returns pod IPs, not a virtual IP. |
| **`dnsPolicy`** | The rule that sets the DNS config of a pod. |

## 4. How it works

The kubelet writes `/etc/resolv.conf` in each pod. The file names the CoreDNS `Service` IP as the name server and lists the search domains.

A short name such as `web` tries the pod namespace first. Then it tries `svc.cluster.local`. A full name with a trailing dot is absolute and is not extended.

CoreDNS runs several plugins. The `kubernetes` plugin answers names for `Service` objects and pods. The `forward` plugin sends other names to the upstream servers.

A headless `Service` returns one A record for each ready pod, so clients can connect to a specific pod.

> **NOTE:** `ndots: 5` is the default. A short external name can cause several failed lookups before the real one. Use a trailing dot for external names.

## 5. Diagrams

```mermaid
flowchart TD
  P[Pod] --> R[resolv.conf]
  R --> CD[CoreDNS service]
  CD --> K[kubernetes plugin]
  CD --> F[forward plugin]
  K --> SVC[Service record]
  F --> UP[Upstream DNS]
```

The diagram shows how one lookup leaves the pod and is answered.

```mermaid
sequenceDiagram
  participant P as Pod
  participant C as CoreDNS
  participant A as API server
  P->>C: Query web.team-a
  C->>A: Read Service
  A-->>C: Cluster IP
  C-->>P: 10.96.143.201
```

The sequence shows the lookup that CoreDNS answers from the API.

## 6. Example

A pod with a custom DNS policy:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: api
spec:
  dnsPolicy: ClusterFirst     # Use cluster DNS first
  dnsConfig:
    options:
      - name: ndots
        value: "2"            # Fewer search attempts
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
```

The CoreDNS `ConfigMap` controls the zones:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: coredns
  namespace: kube-system
data:
  Corefile: |
    .:53 {
        errors
        health
        ready
        kubernetes cluster.local in-addr.arpa ip6.arpa {
          pods insecure
          fallthrough in-addr.arpa ip6.arpa
        }
        forward . /etc/resolv.conf
        cache 30
    }
```

## 7. Procedure

1. Do this: check the CoreDNS pods.
   ```bash
   kubectl get pods -n kube-system -l k8s-app=kube-dns
   ```
   Expected output: two pods in `Running`.
2. Do this: check the CoreDNS `Service`.
   ```bash
   kubectl get svc -n kube-system kube-dns
   ```
   Expected output: `CLUSTER-IP` in the service range, port 53.
3. Do this: run a lookup from a test pod (changes the cluster).
   ```bash
   kubectl run dnstest --rm -it --image=busybox:1.36 --restart=Never -- \
     nslookup web.default.svc.cluster.local
   ```
   Expected output: `Address: 10.96.143.201`.
4. Do this: show the pod resolver file.
   ```bash
   kubectl exec dnstest -- cat /etc/resolv.conf
   ```
5. Do this: read the CoreDNS log.
   ```bash
   kubectl logs -n kube-system -l k8s-app=kube-dns --tail=20
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Name does not resolve | Wrong namespace suffix | Use `<svc>.<ns>.svc.cluster.local`. |
| Lookups are slow | `ndots` causes many attempts | Lower `ndots` or add a trailing dot. |
| All lookups fail | CoreDNS pods are not ready | Check the CoreDNS log and endpoints. |
| External names fail | `forward` plugin cannot reach upstream | Check the node resolver. |
| Headless name returns no A record | No ready pods behind the `Service` | Check the pod readiness. |

## 9. Best practices

1. Use the full name in code when you can.
2. Lower `ndots` for applications with many external calls.
3. Run at least two CoreDNS replicas.
4. Add a `PodDisruptionBudget` for CoreDNS.
5. Monitor DNS error rates and latency.

## 10. Related topics

- [Services](02-services.md)
- [Ingress and Gateway API](04-ingress-gateway-api.md)
- [Network policies](05-network-policies.md)

## 11. Check yourself

1. What is the default cluster domain?
2. Which plugin answers names for `Service` objects?
3. Which file does a pod use for name resolution?
4. What does a headless `Service` return?
5. What does a trailing dot mean in a name?

<details>
<summary>Answers</summary>

1. `cluster.local`.
2. The `kubernetes` plugin.
3. `/etc/resolv.conf`.
4. One A record for each ready pod.
5. The name is absolute and is not extended with search domains.

</details>

## 12. Quick reference

```bash
kubectl get pods -n kube-system -l k8s-app=kube-dns
kubectl get svc -n kube-system kube-dns
kubectl exec p -- cat /etc/resolv.conf
kubectl exec p -- nslookup web.default
kubectl rollout restart deploy/coredns -n kube-system   # Changes the cluster
```

| Name form | Example |
|-----------|---------|
| Short | `web` |
| Namespace | `web.team-a` |
| Full | `web.team-a.svc.cluster.local` |
| Pod | `10-1-2-3.team-a.pod.cluster.local` |
