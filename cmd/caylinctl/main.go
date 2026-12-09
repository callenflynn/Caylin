package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

const caylinLoad = `loadfile(os.getenv("HOME") .. "/Caylin/hyprland/caylin.lua")()`
const caylinComment = "-- this is necessary for caylin"

type status struct {
	Text string `json:"text"`
}

func main() {
	if len(os.Args) > 1 && os.Args[1] == "install-hyprland" {
		if err := installHyprland(); err != nil {
			fmt.Fprintln(os.Stderr, "caylinctl:", err)
			os.Exit(1)
		}
		return
	}

	text := flag.String("text", "", "text shown in the Caylin notch")
	flag.Parse()
	if *text == "" {
		fmt.Fprintln(os.Stderr, "usage: caylinctl -text 'Hello' | caylinctl install-hyprland")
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

func installHyprland() error {
	configHome := os.Getenv("XDG_CONFIG_HOME")
	if configHome == "" {
		home, err := os.UserHomeDir()
		if err != nil {
			return fmt.Errorf("find home directory: %w", err)
		}
		configHome = filepath.Join(home, ".config")
	}

	path := filepath.Join(configHome, "hypr", "hyprland.lua")
	contents, err := os.ReadFile(path)
	if err != nil {
		if os.IsNotExist(err) {
			return fmt.Errorf("%s does not exist; create or enable your hyprland.lua first", path)
		}
		return fmt.Errorf("read %s: %w", path, err)
	}

	if strings.Contains(string(contents), caylinLoad) {
		fmt.Printf("Caylin is already installed in %s\n", path)
		return nil
	}

	addition := "\n\n" + caylinComment + "\n" + caylinLoad + "\n"
	updated := append(contents, []byte(addition)...)
	info, err := os.Stat(path)
	if err != nil {
		return fmt.Errorf("inspect %s: %w", path, err)
	}
	if err := os.WriteFile(path, updated, info.Mode().Perm()); err != nil {
		return fmt.Errorf("update %s: %w", path, err)
	}

	fmt.Printf("Added Caylin to %s\n", path)
	return nil
}
