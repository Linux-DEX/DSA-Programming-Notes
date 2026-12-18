// grpc_overview.go
// gRPC overview (requires protoc + grpc-go; shown as skeleton).

package main

import "fmt"

func main() {
	// gRPC service definition (in .proto):
	// service Greeter { rpc SayHello (HelloRequest) returns (HelloReply); }
	// Generate: protoc --go_out=. --go-grpc_out=. hello.proto

	// Server skeleton:
	// lis, _ := net.Listen("tcp", ":50051")
	// s := grpc.NewServer()
	// pb.RegisterGreeterServer(s, &server{})
	// s.Serve(lis)

	// Client skeleton:
	// conn, _ := grpc.Dial("localhost:50051", grpc.WithTransportCredentials(insecure.NewCredentials()))
	// c := pb.NewGreeterClient(conn)
	// r, _ := c.SayHello(ctx, &pb.HelloRequest{Name: "ada"})

	fmt.Println("gRPC uses HTTP/2 + protobuf; needs codegen.")
}
