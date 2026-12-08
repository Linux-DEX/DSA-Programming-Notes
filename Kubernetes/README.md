---
title: Kubernetes Notes
section: index
level: Beginner
k8s_version: 1.31
tags: [kubernetes, index]
status: draft
---

# Kubernetes Notes

Study notes for Kubernetes. Each note uses ASD-STE100 (Simplified Technical English). Each note has Mermaid diagrams, YAML examples, and `kubectl` procedures.

All notes target Kubernetes **1.31** unless a note says something else. Test every YAML and every command in a local cluster before you use it in production.

## Study order

Read the sections in order. Each section builds on the section before it.

| Order | Section | What you learn |
|-------|---------|----------------|
| 1 | `00-overview` | What Kubernetes is, containers, cluster parts |
| 2 | `01-architecture` | Control plane and node components |
| 3 | `02-workloads` | `Pod`, `ReplicaSet`, `Deployment`, `StatefulSet`, `DaemonSet`, `Job`, probes |
| 4 | `03-configuration` | `ConfigMap`, `Secret`, resources, namespaces, labels |
| 5 | `04-networking` | CNI, `Service`, DNS, `Ingress`, `NetworkPolicy` |
| 6 | `05-storage` | `Volume`, `PersistentVolume`, `StorageClass`, snapshots |
| 7 | `06-scheduling-scaling` | Scheduler flow, affinity, taints, autoscaling |
| 8 | `07-security` | Authentication, RBAC, `ServiceAccount`, pod security |
| 9 | `08-operations` | `kubectl`, observability, troubleshooting, upgrades |
| 10 | `09-ecosystem` | Operators, Helm, GitOps, service mesh |

Read `cheatsheets/` and `glossary.md` at the same time as the sections.

## 00-overview

- [What is Kubernetes](00-overview/01-what-is-kubernetes.md)
- [Container basics](00-overview/02-container-basics.md)
- [Cluster big picture](00-overview/03-cluster-big-picture.md)

## 01-architecture

- [Control plane](01-architecture/01-control-plane.md)
- [API server](01-architecture/02-api-server.md)
- [`etcd`](01-architecture/03-etcd.md)
- [Scheduler](01-architecture/04-scheduler.md)
- [Controller manager](01-architecture/05-controller-manager.md)
- [Worker node components](01-architecture/06-worker-node-components.md)

## 02-workloads

- [Pods](02-workloads/01-pods.md)
- [ReplicaSet](02-workloads/02-replicaset.md)
- [Deployments](02-workloads/03-deployments.md)
- [StatefulSet](02-workloads/04-statefulset.md)
- [DaemonSet](02-workloads/05-daemonset.md)
- [Jobs and CronJobs](02-workloads/06-jobs-cronjobs.md)
- [Probes and lifecycle](02-workloads/07-probes-and-lifecycle.md)

## 03-configuration

- [ConfigMaps](03-configuration/01-configmaps.md)
- [Secrets](03-configuration/02-secrets.md)
- [Resource requests and limits](03-configuration/03-resources-requests-limits.md)
- [Namespaces, labels, annotations](03-configuration/04-namespaces-labels-annotations.md)

## 04-networking

- [Pod network and CNI](04-networking/01-pod-network-cni.md)
- [Services](04-networking/02-services.md)
- [DNS and CoreDNS](04-networking/03-dns-coredns.md)
- [Ingress and Gateway API](04-networking/04-ingress-gateway-api.md)
- [Network policies](04-networking/05-network-policies.md)

## 05-storage

- [Volumes](05-storage/01-volumes.md)
- [PersistentVolume and PersistentVolumeClaim](05-storage/02-pv-pvc.md)
- [StorageClass and CSI](05-storage/03-storageclass-csi.md)
- [Snapshots](05-storage/04-snapshots.md)

## 06-scheduling-scaling

- [Scheduling flow](06-scheduling-scaling/01-scheduling-flow.md)
- [Affinity, taints, tolerations](06-scheduling-scaling/02-affinity-taints-tolerations.md)
- [Topology and priority](06-scheduling-scaling/03-topology-priority.md)
- [HPA, VPA, Cluster Autoscaler](06-scheduling-scaling/04-hpa-vpa-cluster-autoscaler.md)

## 07-security

- [Authentication and RBAC](07-security/01-authn-authz-rbac.md)
- [ServiceAccounts](07-security/02-serviceaccounts.md)
- [Pod security and context](07-security/03-pod-security-context.md)
- [Admission, secrets, supply chain](07-security/04-admission-secrets-supply-chain.md)

## 08-operations

- [`kubectl` essentials](08-operations/01-kubectl-essentials.md)
- [Observability](08-operations/02-observability.md)
- [Troubleshooting](08-operations/03-troubleshooting.md)
- [Backup and upgrade](08-operations/04-backup-upgrade.md)
- [Node maintenance](08-operations/05-node-maintenance.md)

## 09-ecosystem

- [CRDs and operators](09-ecosystem/01-crd-operators.md)
- [Helm and Kustomize](09-ecosystem/02-helm-kustomize.md)
- [GitOps](09-ecosystem/03-gitops.md)
- [Service mesh](09-ecosystem/04-service-mesh.md)
- [Managed Kubernetes and local tools](09-ecosystem/05-managed-kubernetes-and-local-tools.md)

## Practice

- [Lab 01: first deployment](labs/lab-01-first-deployment.md)

## Reference

- [`kubectl` cheat sheet](cheatsheets/kubectl.md)
- [`kubectl` full command reference](cheatsheets/kubectl-full-reference.md)
- [YAML snippets](cheatsheets/yaml-snippets.md)
- [Glossary](glossary.md)
- [Note template](templates/note-template.md)

## Dependencies

These notes use the tools below.

| Tool | Use |
|------|-----|
| `kubectl` | Cluster commands |
| `kind` | Local test cluster |
| `minikube` | Local test cluster, alternative to `kind` |
| `helm` | Charts, see `09-ecosystem/02-helm-kustomize.md` |
| `kustomize` | Manifest variants |

Install `kind` or `minikube` before you start the labs.
