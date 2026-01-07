package main

import (
	"net/http"
)

func main() {
	http.HandleFunc("GET /{id}", func(rw http.ResponseWriter, r *http.Request) {
		// Distribute func
		// Return response
	})

	http.HandleFunc("POST /", func(rw http.ResponseWriter, r *http.Request) {
		// Distribute func
		// Return response
	})
}

type Node struct {
	code  string
	queue [1024]int
}

var nodes = [3]Node{
	{code: "us-east-1"}, {code: "as-south-1"}, {code: "as-east-1"},
}

func distributeJob(r *http.Request, requestType string) {
	// send request to currentNode
}
