---
title: Glossary
section: reference
level: Beginner
k8s_version: 1.31
tags: [kubernetes, glossary, terms]
status: draft
---

# Glossary

Use one term for one meaning. Add each new term to this list. Keep each meaning to one sentence.

## A to C

| Term | Meaning |
|------|---------|
| **Admission** | A step that the API server runs after authentication and before it saves an object. |
| **Affinity** | A scheduling rule that attracts a pod to a node or to another pod. |
| **Annotation** | A key and a value that stores non-identifying data for tools. |
| **API group** | A set of related API resources, for example `apps` or `batch`. |
| **`apiVersion`** | The API group and version that a manifest uses, for example `apps/v1`. |
| **CNI** | Container Network Interface: the plugin standard that gives each pod an IP address. |
| **Control plane** | The set of components that store cluster state and make decisions. |
| **Controller** | A loop that compares the desired state with the actual state and corrects the difference. |
| **CRD** | CustomResourceDefinition: an object that adds a new resource type to the API server. |
| **CSI** | Container Storage Interface: the plugin standard that connects storage to pods. |

## D to H

| Term | Meaning |
|------|---------|
| **`DaemonSet`** | A workload that runs one pod on each selected node. |
| **`Deployment`** | A workload that manages a `ReplicaSet` and supports rolling updates. |
| **Desired state** | The state that you declare in a manifest. |
| **`etcd`** | The key-value store that holds all cluster state. |
| **Eviction** | The removal of a pod from a node, for example when the node is low on memory. |
| **Finalizer** | A key that stops object deletion until a controller completes cleanup. |
| **`Gateway API`** | A set of resources for L4 and L7 routing outside the core API. |
| **`HorizontalPodAutoscaler`** | A controller that changes the replica count from a metric. |

## I to N

| Term | Meaning |
|------|---------|
| **`Ingress`** | A resource that routes external HTTP traffic to a `Service`. |
| **Kubelet** | The node agent that starts and monitors pods. |
| **`kube-proxy`** | The node component that programs `Service` routing rules. |
| **`Label`** | A key and a value that identifies an object for selection. |
| **Limit** | The maximum resource amount that a container can use. |
| **Manifest** | A YAML or JSON file that declares one or more objects. |
| **Namespace** | A logical partition that groups names and scopes access control. |
| **Node** | A machine that runs pods. |

## O to R

| Term | Meaning |
|------|---------|
| **Operator** | A controller that manages a custom resource and its lifecycle. |
| **`PersistentVolume`** | A storage volume that exists apart from a pod. |
| **`PersistentVolumeClaim`** | A request for storage that binds to a `PersistentVolume`. |
| **`Pod`** | The smallest deployable unit: one or more containers with shared network and storage. |
| **Probe** | A check that the kubelet runs against a container. |
| **QoS class** | A priority class that the kubelet assigns from resource requests and limits. |
| **RBAC** | Role-Based Access Control: rules that allow actions on resources. |
| **`ReplicaSet`** | A workload that keeps a fixed number of identical pods. |
| **Request** | The resource amount that the scheduler reserves for a container. |
| **Resource quota** | A limit on the total resources that a namespace can use. |

## S to Z

| Term | Meaning |
|------|---------|
| **`Secret`** | An object that holds sensitive data in base64 encoding. |
| **`Service`** | A stable IP address and DNS name for a set of pods. |
| **`ServiceAccount`** | An identity for processes that run in a pod. |
| **`StatefulSet`** | A workload that gives each pod a stable name, identity, and storage. |
| **`StorageClass`** | A template that tells the cluster how to create storage. |
| **Taint** | A node mark that repels pods without a matching toleration. |
| **Toleration** | A pod mark that allows scheduling on a tainted node. |
| **Topology** | The physical or logical location of a node, for example a zone. |
| **`Volume`** | A directory that pods mount and that can outlive a container. |
| **Workload** | A controller object that manages pods, for example a `Deployment`. |

## Style rules for this glossary

1. Write the term in bold on the left column.
2. Write one sentence on the right column.
3. Use the same spelling in every note.
4. Write object names in code style, for example `Deployment`.
