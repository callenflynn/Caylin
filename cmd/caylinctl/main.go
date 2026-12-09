package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"
)

type status struct {
	Text string `json:"text"`
}

func main() {
	text := flag.String("text", "", "text shown in the Caylin notch")
	flag.Parse()
	if *text == "" {
		fmt.Fprintln(os.Stderr, "usage: caylinctl -text 'Hello'")
		os.Exit(2)
	}

	runtime := os.Getenv("XDG_RUNTIME_DIR")
	if runtime == "" {
		runtime = "/tmp"
	}
	data, err := json.Marshal(status{Text: *text})
	if err != nil {
		panic(err)
	}
	path := filepath.Join(runtime, "caylin.status.json")
	if err := os.WriteFile(path, data, 0o600); err != nil {
		panic(err)
	}
	fmt.Println(path)
}
