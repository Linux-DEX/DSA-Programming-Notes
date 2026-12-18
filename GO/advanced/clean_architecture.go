// clean_architecture.go
// Clean architecture / hexagonal sketch.

package main

import "fmt"

// Domain entity.
type User struct{ ID int; Name string }

// Port (interface) defined in domain.
type UserRepository interface {
	FindByID(id int) (User, error)
}

// Use case depends on port.
type UserService struct{ repo UserRepository }

func (s *UserService) Get(id int) (User, error) {
	return s.repo.FindByID(id)
}

// Adapter implements port.
type InMemoryRepo struct{ data map[int]User }

func (r *InMemoryRepo) FindByID(id int) (User, error) {
	u, ok := r.data[id]
	if !ok {
		return User{}, fmt.Errorf("not found")
	}
	return u, nil
}

func main() {
	repo := &InMemoryRepo{data: map[int]User{1: {ID: 1, Name: "ada"}}}
	svc := &UserService{repo: repo}
	u, _ := svc.Get(1)
	fmt.Printf("%+v\n", u)
}
