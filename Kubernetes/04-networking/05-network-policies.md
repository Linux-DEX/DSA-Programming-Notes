---
title: Network policies
section: 04-networking
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, networking, security, networkpolicy]
status: draft
---

# Network policies

## 1. Summary

A `NetworkPolicy` limits which pods can send traffic to a group of pods, and which destinations they can reach. The object is declarative, and a CNI plugin enforces it. Kubernetes has no built-in enforcement.

## 2. Why it matters

By default, every pod can reach every other pod. One compromised pod can then scan the whole cluster. A policy narrows the paths between workloads and limits the damage. It also documents the intended traffic.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`podSelector`** | The pods that the policy applies to. |
| **`ingress`** | Rules for incoming traffic. |
| **`egress`** | Rules for outgoing traffic. |
| **`namespaceSelector`** | A rule that matches namespaces by label. |
| **Default deny** | A policy with an empty pod selector and no rules. |
| **Enforcement** | The work of the CNI plugin, not the API server. |

## 4. How it works

A policy selects pods with `podSelector`. An empty selector selects every pod in the namespace.

The rules are additive. If any policy allows a flow, the flow is allowed. A pod with no policy selected is open to all traffic.

For `ingress`, a rule can list `podSelector`, `namespaceSelector`, `ipBlock`, and ports as `and` conditions inside one item. Separate items are `or` conditions.

For `egress`, the same structure limits the destinations. Without an egress rule, a selected pod cannot start outbound connections.

> **WARNING:** A default-deny policy for egress also blocks DNS. Add an egress rule for UDP port 53 to CoreDNS.

> **NOTE:** The API server accepts a policy even when the CNI cannot enforce it. Check the CNI documentation for support.

## 5. Diagrams

```mermaid
flowchart TD
  FE[Frontend pods] -->|Port 8080| API[API pods]
  API -->|Port 5432| DB[Database pods]
  OTHER[Other pods] -.->|Denied| API
  API -.->|Denied| WEB[Internet]
```

The diagram shows the allowed paths and the blocked paths.

```mermaid
sequenceDiagram
  participant P as Client pod
  participant N as CNI plugin
  participant S as Server pod
  P->>N: Packet to 10.244.1.7
  N->>N: Check policies
  N-->>P: Drop or allow
  N->>S: Forward if allowed
```

The sequence shows that the CNI plugin makes the decision.

## 6. Example

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: api-policy
  namespace: team-a
spec:
  podSelector:
    matchLabels:
      app: api                  # This policy applies to the API pods
  policyTypes:
    - Ingress
    - Egress
  ingress:
    - from:
        - podSelector:
            matchLabels:
              app: frontend     # Only the frontend may connect
      ports:
        - protocol: TCP
          port: 8080
  egress:
    - to:
        - podSelector:
            matchLabels:
              app: db           # Only the database is reachable
      ports:
        - protocol: TCP
          port: 5432
    - to:
        - namespaceSelector:
            matchLabels:
              kubernetes.io/metadata.name: kube-system
      ports:
        - protocol: UDP
          port: 53              # DNS must stay open
```

## 7. Procedure

1. Do this: test connectivity before the policy (changes the cluster).
   ```bash
   kubectl run client --image=busybox:1.36 --restart=Never -- sleep 3600
   kubectl exec client -- wget -qO- --timeout=2 http://api:8080
   ```
   Expected output: the response body.
2. Do this: apply the policy (changes the cluster).
   ```bash
   kubectl apply -f policy.yaml
   ```
   Expected output:
   ```
   networkpolicy.networking.k8s.io/api-policy created
   ```
3. Do this: repeat the test from a pod that the policy allows and from one that it does not.
   ```bash
   kubectl exec client -- wget -qO- --timeout=2 http://api:8080
   ```
   Expected output: a timeout when the pod labels do not match.
4. Do this: list the policies.
   ```bash
   kubectl get networkpolicy -A
   ```
5. Do this: describe a policy to check the selectors.
   ```bash
   kubectl describe networkpolicy api-policy -n team-a
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Policy has no effect | The CNI does not enforce policy | Switch to a CNI that supports it. |
| DNS stops after an egress rule | Port 53 is blocked | Add the DNS egress rule. |
| All traffic is blocked | Selectors do not match any pod | Check the pod labels. |
| Health checks fail | The probe source is a node IP | Add an `ipBlock` for the node range. |
| Namespace rule does not match | The namespace has no label | Label the namespace. |

## 9. Best practices

1. Start with a default-deny policy in each namespace.
2. Allow only the ports that the application needs.
3. Always keep DNS egress open.
4. Label namespaces so rules can select them.
5. Test each policy with a real connection.

## 10. Related topics

- [Services](02-services.md)
- [Pod network and CNI](01-pod-network-cni.md)
- [Namespaces, labels, annotations](../03-configuration/04-namespaces-labels-annotations.md)
- [Service mesh](../09-ecosystem/04-service-mesh.md)

## 11. Check yourself

1. Which component enforces a policy?
2. What does an empty `podSelector` select?
3. Are policies additive or exclusive?
4. Which egress rule does DNS need?
5. What happens to a pod with no selected policy?

<details>
<summary>Answers</summary>

1. The CNI plugin.
2. Every pod in the namespace.
3. Additive; any allow rule permits the flow.
4. UDP port 53 to CoreDNS.
5. All traffic is allowed.

</details>

## 12. Quick reference

```bash
kubectl get networkpolicy -A             # All policies
kubectl describe netpol api-policy       # Selectors and rules
kubectl apply -f deny-all.yaml           # Default deny (changes the cluster)
kubectl get pod p --show-labels          # Check selector labels
kubectl get ns --show-labels             # Namespace labels
```

| Field | Meaning |
|-------|---------|
| `spec.podSelector` | Target pods |
| `spec.policyTypes` | `Ingress`, `Egress`, or both |
| `ingress[].from` | Allowed sources |
| `egress[].to` | Allowed destinations |
| `ipBlock.cidr` | IP range rule |
