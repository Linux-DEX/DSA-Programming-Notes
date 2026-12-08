---
title: kubectl full command reference
section: cheatsheets
level: Beginner
k8s_version: 1.31
tags: [kubernetes, cheatsheet, kubectl, reference]
status: draft
---

# kubectl full command reference

## 1. Summary

This page lists every `kubectl` command. Each entry gives the command, the usual flags, and one short example. Commands that change the cluster are marked **(changes the cluster)**.

Use [`kubectl.md`](kubectl.md) for the short one-page version. Use this page when you need a command that is not on the short page.

## 2. How to read this page

The general form is:

```bash
kubectl <command> <type> <name> [flags]
```

- `<command>` is a verb, for example `get` or `apply`.
- `<type>` is a resource, for example `pod` or `deploy`. Use the short name.
- `<name>` is one object name or a label selector.
- `[flags]` change the request or the output.

Get help for any command:

```bash
kubectl --help
kubectl get --help
kubectl explain deployment.spec.strategy
```

## 3. Global flags

These flags work with most commands.

| Flag | Meaning |
|------|---------|
| `-n`, `--namespace` | Namespace of the request. Default is the context namespace. |
| `-A`, `--all-namespaces` | Send the request to all namespaces. |
| `-o`, `--output` | Output format: `wide`, `yaml`, `json`, `name`, `jsonpath`, `custom-columns`, `go-template`. |
| `-l`, `--selector` | Label selector, for example `app=web,tier=front`. |
| `--field-selector` | Field filter, for example `status.phase=Failed`. |
| `-f`, `--filename` | File or directory with manifests. `-f -` reads stdin. |
| `-k`, `--kustomize` | Directory with a `kustomization.yaml`. |
| `-c`, `--container` | Container name inside a pod. |
| `--context` | Use this kubeconfig context for one command. |
| `--kubeconfig` | Use this kubeconfig file. |
| `--cluster` | Use this cluster entry. |
| `--user` | Use this user entry. |
| `--server` | API server address. |
| `--token` | Bearer token for authentication. |
| `--as` | Impersonate a user, for example `--as=alice`. |
| `--as-group` | Impersonate a group. |
| `--dry-run=server` | Validate on the server and do not save. |
| `--dry-run=client` | Print the object on the client and do not send it. |
| `--validate=strict` | Check the schema before the request. |
| `--watch`, `-w` | Stream changes after the list. |
| `--all` | Select every object of the type in the namespace. |
| `--grace-period` | Seconds before a pod stops. |
| `--force` | Delete immediately or overwrite the field. |
| `--timeout` | Stop the request after this time, for example `30s`. |
| `--v` | Log level, for example `--v=6`. |
| `--request-timeout` | Timeout for one API call. |
| `-it` | Interactive TTY. Use with `exec` and `debug`. |
| `--chunk-size` | Objects per list page. Keep the default on big clusters. |
| `--show-labels` | Add the label column to `get`. |
| `--sort-by` | Sort the list by a field or a column. |
| `--no-headers` | Remove the header row from a table. |
| `--template` | Go template for the output. |
| `--raw` | Send a raw request path, for example `--raw=/healthz`. |

## 4. Command index

| Command | Purpose |
|---------|---------|
| `annotate` | Add or change an annotation. |
| `api-resources` | List the resource types on the server. |
| `api-versions` | List served API versions. |
| `apply` | Create or update from a file. |
| `attach` | Attach to a running container. |
| `auth` | Check permissions. |
| `autoscale` | Create or change a HorizontalPodAutoscaler. |
| `certificate` | Approve certificate signing requests. |
| `cluster-info` | Show the control plane endpoint. |
| `completion` | Generate shell completion. |
| `config` | Read and change kubeconfig. |
| `cordon` | Stop new pods on a node. |
| `cp` | Copy files to and from a container. |
| `create` | Create an object from a subcommand or a file. |
| `debug` | Start a debug container or a copy of a pod. |
| `delete` | Delete objects. |
| `describe` | Show the object with events. |
| `diff` | Compare a file with the live object. |
| `drain` | Remove pods from a node. |
| `edit` | Edit a live object in an editor. |
| `events` | List events. |
| `exec` | Run a command in a container. |
| `explain` | Show field documentation. |
| `expose` | Create a Service for a workload. |
| `get` | List or read objects. |
| `kustomize` | Print the output of a kustomization. |
| `label` | Add or change a label. |
| `logs` | Print container logs. |
| `options` | List the flags of all commands. |
| `patch` | Change fields with a patch. |
| `plugin` | Run and list client plugins. |
| `port-forward` | Forward a local port to a pod or Service. |
| `proxy` | Run a local proxy to the API server. |
| `replace` | Replace a live object with a file. |
| `rollout` | Control a rollout. |
| `run` | Create a pod from an image. |
| `scale` | Change the replica count. |
| `set` | Change one field of a workload. |
| `taint` | Change node taints. |
| `top` | Show CPU and memory use. |
| `uncordon` | Allow new pods on a node. |
| `version` | Show the client and server version. |
| `wait` | Wait for a condition. |
| `alpha`, `beta` | Experimental commands. Do not use in production. |

## 5. Cluster and context

```bash
kubectl cluster-info                                   # Control plane endpoint
kubectl cluster-info dump -o dir/                       # Dump cluster state
kubectl version                                        # Client and server version
kubectl version --client -o yaml                       # Client only
kubectl api-versions                                   # Served API versions
kubectl api-resources                                  # Resource types
kubectl api-resources --namespaced=false                # Cluster-scoped types
kubectl api-resources --api-group=apps                  # One API group
kubectl get --raw /healthz                             # Raw API request
kubectl get --raw /readyz?verbose                      # Readiness detail
kubectl get componentstatuses                          # Legacy, often empty
```

`kubectl config` reads and changes kubeconfig:

```bash
kubectl config view                                    # Full kubeconfig, secrets hidden
kubectl config view --minify                            # Current context only
kubectl config get-contexts                             # All contexts
kubectl config current-context                          # Active context
kubectl config use-context kind-lab                     # Switch context
kubectl config set-context --current --namespace=team-a # Default namespace
kubectl config set-context lab --cluster=kind-lab --user=kind-lab
kubectl config rename-context old new
kubectl config delete-context lab
kubectl config get-clusters
kubectl config set-cluster kind-lab --server=https://127.0.0.1:6443
kubectl config set-credentials alice --token=REDACTED
kubectl config unset users.alice.token
```

## 6. Read objects

```bash
kubectl get pods                                       # Default namespace
kubectl get pods -A -o wide                            # All namespaces, node column
kubectl get pod web-0 -o yaml                          # Full object
kubectl get deploy web -o json                         # JSON
kubectl get pods --show-labels
kubectl get pods -l app=web,tier=front
kubectl get pods --field-selector=status.phase=Running
kubectl get events --sort-by=.lastTimestamp            # Newest last
kubectl get events -A --field-selector=type=Warning
kubectl describe pod web-0                             # Spec, status, events
kubectl describe node worker-1
kubectl explain pod.spec.containers                    # Field docs
kubectl explain deployment --recursive                  # All fields
kubectl get pods -w                                    # Watch changes
kubectl get pods -o name                               # Names only
kubectl get all -n team-a                              # Common types together
kubectl get pods -o wide --sort-by=.spec.nodeName
kubectl get nodes -o custom-columns=NAME:.metadata.name,CPU:.status.capacity.cpu
kubectl get pod web-0 -o jsonpath='{.status.podIP}'
kubectl top pod -A --sort-by=memory                    # Needs metrics-server
kubectl top node
kubectl wait --for=condition=Ready pod/web-0 --timeout=60s
kubectl wait --for=delete pod/web-0 --timeout=120s
kubectl diff -f deploy.yaml                            # File against live object
```

## 7. Create and change objects **(changes the cluster)**

Apply is the usual way to change objects:

```bash
kubectl apply -f deploy.yaml                           # Create or update
kubectl apply -f dir/                                  # Every file in a directory
kubectl apply -k overlays/prod                         # Kustomize
kubectl apply -f deploy.yaml --dry-run=server           # Validate only
kubectl apply -f deploy.yaml --prune -l app=web         # Remove objects not in the file
kubectl create -f deploy.yaml                           # Create only, fails if it exists
kubectl replace -f deploy.yaml                          # Full replace
kubectl replace --force -f deploy.yaml                  # Delete and create again
kubectl delete -f deploy.yaml
kubectl edit deploy web                                # Editor on the live object
kubectl patch deploy web -p '{"spec":{"replicas":3}}'   # Strategic merge patch
kubectl patch deploy web --type=json -p '[{"op":"replace","path":"/spec/replicas","value":3}]'
kubectl annotate deploy web owner=team-a
kubectl annotate deploy web owner-                     # Remove the annotation
kubectl label deploy web tier=front
kubectl label deploy web tier- --overwrite             # Remove the label
kubectl scale deploy web --replicas=5
kubectl scale --replicas=5 -f deploy.yaml
kubectl autoscale deploy web --min=2 --max=10 --cpu-percent=70
kubectl expose deploy web --port=80 --target-port=8080 --type=ClusterIP
kubectl run shell --image=busybox:1.36 --rm -it -- sh
kubectl run web --image=nginx:1.27 --port=80 --dry-run=client -o yaml > pod.yaml
```

`kubectl create` has one subcommand for each common type:

```bash
kubectl create namespace team-a
kubectl create deployment web --image=nginx:1.27 --replicas=2
kubectl create service clusterip web --tcp=80:8080
kubectl create configmap app --from-literal=KEY=value
kubectl create configmap app --from-file=app.properties
kubectl create secret generic db --from-literal=password=REDACTED
kubectl create secret tls site --cert=tls.crt --key=tls.key
kubectl create secret docker-registry reg --docker-server=reg.example.com \
  --docker-username=user --docker-password=REDACTED
kubectl create serviceaccount build
kubectl create role reader --verb=get,list --resource=pods
kubectl create rolebinding read-pods --role=reader --serviceaccount=team-a:build
kubectl create clusterrole node-reader --verb=get,list --resource=nodes
kubectl create clusterrolebinding node-reader --clusterrole=node-reader --user=alice
kubectl create ingress site --rule="app.example.com/*=web:80"
kubectl create job once --image=busybox:1.36 -- echo hi
kubectl create cronjob nightly --image=busybox:1.36 --schedule="0 2 * * *" -- echo hi
kubectl create priorityclass high --value=100000
kubectl create quota team-a --hard=pods=20,requests.cpu=4
kubectl create poddisruptionbudget web --selector=app=web --min-available=1
kubectl create token build                              # ServiceAccount token
```

`kubectl set` changes one field and keeps the object:

```bash
kubectl set image deploy/web nginx=nginx:1.27.1
kubectl set env deploy/web LOG_LEVEL=debug
kubectl set env deploy/web --from=configmap/app
kubectl set env deploy/web LOG_LEVEL-                     # Remove the variable
kubectl set resources deploy/web --limits=cpu=500m,memory=256Mi
kubectl set resources deploy/web --requests=cpu=100m
kubectl set serviceaccount deploy/web build
kubectl set selector svc web app=web-v2
kubectl set subject rolebinding read-pods --serviceaccount=team-a:ci
```

## 8. Delete and cleanup **(changes the cluster)**

```bash
kubectl delete pod web-0
kubectl delete pod web-0 --grace-period=0 --force       # Last resort
kubectl delete -f deploy.yaml
kubectl delete pods -l app=web
kubectl delete pods --field-selector=status.phase=Failed
kubectl delete namespace team-a                          # Deletes all objects inside
kubectl delete pvc data-web-0                            # Data can be lost
kubectl cordon worker-1                                  # Stop new pods
kubectl drain worker-1 --ignore-daemonsets --delete-emptydir-data
kubectl drain worker-1 --ignore-daemonsets --dry-run=server
kubectl uncordon worker-1                                # Allow new pods
kubectl taint node worker-1 gpu=true:NoSchedule
kubectl taint node worker-1 gpu=true:NoSchedule-         # Remove the taint
kubectl taint node worker-1 dedicated=team-a:NoExecute --overwrite
```

## 9. Rollouts

```bash
kubectl rollout status deploy/web
kubectl rollout history deploy/web
kubectl rollout history deploy/web --revision=2
kubectl rollout undo deploy/web                          # Back one revision
kubectl rollout undo deploy/web --to-revision=1
kubectl rollout restart deploy/web                       # New pods, same spec
kubectl rollout pause deploy/web
kubectl rollout resume deploy/web
kubectl rollout status statefulset/db
kubectl rollout status daemonset/agent
```

## 10. Logs, shells, and files

```bash
kubectl logs web-0
kubectl logs web-0 -c app
kubectl logs web-0 --previous                            # Last stopped run
kubectl logs deploy/web --tail=100 -f
kubectl logs -l app=web --prefix --max-log-requests=5
kubectl logs web-0 --since=10m
kubectl exec web-0 -- env
kubectl exec -it web-0 -- sh
kubectl exec web-0 -c app -- ls /app
kubectl attach -it web-0                                 # Attach to PID 1
kubectl cp web-0:/tmp/report.txt ./report.txt
kubectl cp ./config.yaml web-0:/etc/app/config.yaml
kubectl port-forward pod/web-0 8080:80
kubectl port-forward svc/web 8080:80
kubectl port-forward deploy/web 8080:80
kubectl proxy --port=8001                                # Local API gateway
kubectl debug web-0 -it --image=busybox:1.36             # Debug container
kubectl debug web-0 -it --image=busybox:1.36 --target=app
kubectl debug node/worker-1 -it --image=busybox:1.36     # Node shell
kubectl debug -it web --image=busybox:1.36 --copy-to=web-debug
```

## 11. Access checks and certificates

```bash
kubectl auth can-i create pods
kubectl auth can-i delete nodes --all-namespaces
kubectl auth can-i '*' '*' --as=system:serviceaccount:team-a:build
kubectl auth whoami                                      # Current identity
kubectl auth reconcile -f rbac.yaml                      # Fix RBAC rules
```

```bash
kubectl certificate approve csr-name
kubectl certificate deny csr-name
kubectl get csr
```

## 12. Client tools

```bash
kubectl completion bash > /etc/bash_completion.d/kubectl
kubectl completion zsh > "${fpath[1]}/_kubectl"
kubectl completion fish | source
kubectl kustomize overlays/prod                          # Print built YAML
kubectl plugin list                                      # Installed plugins
kubectl plugin list --name-only
kubectl options                                          # All flags
kubectl alpha events                                     # Experimental
kubectl beta events
```

Client plugins run as `kubectl-<name>` on `PATH`:

```bash
kubectl neat get pod web-0 -o yaml                        # Plugin: strip fields
kubectl tree deploy web                                  # Plugin: owner tree
kubectl ctx                                             # Plugin: switch context
kubectl ns team-a                                       # Plugin: switch namespace
```

## 13. Removed commands

These commands are not in Kubernetes 1.31. Use the replacement.

| Removed | Replacement |
|---------|-------------|
| `kubectl rolling-update` | `kubectl rollout` with a `Deployment`. |
| `kubectl stop` | `kubectl delete`. |
| `kubectl convert` | `kubectl-convert` plugin. |
| `kubectl run --generator` | Plain `kubectl run`, or `create deployment`. |
| `kubectl get --export` | `-o yaml` and delete managed fields by hand. |

## 14. Output and formatting

```bash
-o wide                                            # Extra columns
-o yaml                                            # Full object
-o json                                            # JSON
-o name                                            # Resource/name only
-o jsonpath='{.items[*].metadata.name}'            # Field query
-o jsonpath='{range .items[*]}{.metadata.name}{"\n"}{end}'
-o go-template='{{range .items}}{{.metadata.name}}{{"\n"}}{{end}}'
-o custom-columns=NAME:.metadata.name,NODE:.spec.nodeName
--sort-by=.metadata.creationTimestamp
--no-headers
--show-labels
--watch
```

## 15. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `error: the server doesn't have a resource type` | Wrong resource name or CRD not installed. | Run `kubectl api-resources` and use the listed name. |
| `error: You must be logged in to the server` | Expired token or wrong context. | Run `kubectl config current-context` and check the credentials. |
| `Error from server (Forbidden)` | RBAC denies the verb. | Test with `kubectl auth can-i <verb> <resource>`. |
| `Error from server (NotFound)` | Wrong namespace or wrong name. | Add `-n <namespace>` or list with `-A`. |
| `error: resource mapping not found` | `apiVersion` or `kind` is wrong. | Run `kubectl apply --dry-run=server` and fix the field. |
| `unable to forward port` | Local port already in use. | Choose another local port. |
| `error: unable to upgrade connection` | The container has no shell or the image is distroless. | Use `kubectl debug` with a debug image. |
| `no matches for kind` in Kustomize | CRD is not installed in the cluster. | Install the CRD first. |

## 16. Best practices

- Use `apply` for declared state. Use `create` only for one-time objects.
- Always run `--dry-run=server` before a wide change.
- Use `-n` in every command. Do not trust the context namespace during an incident.
- Prefer `-l` selectors over long lists of names.
- Use `--as` to test RBAC before you grant a role.
- Keep `kubectl diff -f` in the change review.
- Do not use `--force` on pods unless the pod cannot stop.

## 17. Related topics

- [`kubectl` cheat sheet](kubectl.md)
- [YAML snippets](yaml-snippets.md)
- [`kubectl` essentials](../08-operations/01-kubectl-essentials.md)
- [Troubleshooting](../08-operations/03-troubleshooting.md)
- [Node maintenance](../08-operations/05-node-maintenance.md)
- [Authentication and RBAC](../07-security/01-authn-authz-rbac.md)
