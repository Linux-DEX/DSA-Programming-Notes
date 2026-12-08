---
title: kubectl cheat sheet
section: cheatsheets
level: Beginner
k8s_version: 1.31
tags: [kubernetes, cheatsheet, kubectl]
status: draft
---

# kubectl cheat sheet

## 1. Summary

One page of the most used `kubectl` commands. Commands that change the cluster are marked. Every command works with Kubernetes 1.31. For every command and every flag, see [`kubectl-full-reference.md`](kubectl-full-reference.md).

## 2. Why it matters

You need the right command during an incident without a search. This page groups commands by task.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`-n`** | Namespace for the request. |
| **`-A`** | All namespaces. |
| **`-o`** | Output format. |
| **`-l`** | Label selector. |
| **`--field-selector`** | Field filter. |
| **`--dry-run=server`** | Validate without saving. |

## 4. Context

```bash
kubectl config current-context            # Active context
kubectl config get-contexts               # All contexts
kubectl config use-context NAME           # Switch
kubectl config set-context --current --namespace=team-a
kubectl cluster-info                      # Control plane endpoint
kubectl version --client
```

## 5. Read

```bash
kubectl get pods -A -o wide
kubectl get all -n team-a
kubectl get pod p -o yaml
kubectl get pod p -o jsonpath='{.status.podIP}'
kubectl get pods --show-labels
kubectl get pods -o custom-columns=NAME:.metadata.name,NODE:.spec.nodeName
kubectl describe pod p
kubectl get events --sort-by=.lastTimestamp | tail
kubectl get events --field-selector involvedObject.name=p
kubectl api-resources
kubectl explain deployment.spec.strategy
```

## 6. Logs and exec

```bash
kubectl logs p                          # One container
kubectl logs p -c name                  # Named container
kubectl logs deploy/web --tail=100 -f    # All pods of a workload
kubectl logs p --previous                # Last crashed run
kubectl exec -it p -- sh                 # Shell
kubectl exec p -- env                    # Environment variables
kubectl port-forward svc/web 8080:80     # Local port
kubectl debug -it p --image=busybox:1.36 --target=app
kubectl cp p:/tmp/file ./file            # Copy out
```

## 7. Change the cluster

```bash
kubectl apply -f file.yaml               # Create or update
kubectl apply -k dir                     # Kustomize
kubectl apply -f file.yaml --dry-run=server   # Validate only
kubectl create namespace team-a
kubectl delete -f file.yaml
kubectl delete pod p --grace-period=0 --force  # Last resort
kubectl scale deploy/web --replicas=5
kubectl set image deploy/web nginx=nginx:1.27.1
kubectl label node n node-pool=gpu
kubectl taint node n key=value:NoSchedule
kubectl cordon node
kubectl drain node --ignore-daemonsets --delete-emptydir-data
kubectl uncordon node
```

## 8. Rollouts

```bash
kubectl rollout status deploy/web
kubectl rollout history deploy/web
kubectl rollout undo deploy/web
kubectl rollout undo deploy/web --to-revision=2
kubectl rollout restart deploy/web
kubectl rollout pause deploy/web
kubectl rollout resume deploy/web
```

## 9. Troubleshoot

```bash
kubectl get pod p -o wide                       # Status and node
kubectl describe pod p | tail -10               # Events
kubectl get pod p -o jsonpath='{.status.containerStatuses[0].lastState}'
kubectl top pod -A --sort-by=memory | head -5
kubectl get pods -A --field-selector=status.phase!=Running
kubectl get node n -o wide
kubectl describe node n | grep -A6 Conditions
kubectl auth can-i create pods --as=system:serviceaccount:ns:sa
kubectl get endpointslices -l kubernetes.io/service-name=web
```

## 10. Formatting

```bash
-o wide                       # Extra columns
-o yaml                       # Full object
-o json                       # JSON
-o name                       # Resource name only
-o jsonpath='{.items[*].metadata.name}'
-o custom-columns=NAME:.metadata.name
--sort-by=.metadata.creationTimestamp
--no-headers
```

## 11. Related topics

- [`kubectl` full command reference](kubectl-full-reference.md)
- [`kubectl` essentials](../08-operations/01-kubectl-essentials.md)
- [Troubleshooting](../08-operations/03-troubleshooting.md)
- [YAML snippets](yaml-snippets.md)
