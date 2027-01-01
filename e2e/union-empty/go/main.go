// Probes for unset, known, and future response variants. Run by e2e/union-empty.mjs.
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"strings"

	sdk "go.cadenya.com/cadenya-go"
)

type wrapper struct {
	Config *sdk.AIProviderConfig `json:"config,omitempty"`
}

func main() {
	failures := 0
	check := func(label string, ok bool, detail string) {
		if ok {
			fmt.Printf("ok  go: %s\n", label)
		} else {
			failures++
			fmt.Printf("FAIL go: %s: %s\n", label, detail)
		}
	}
	noVariant := func(u *sdk.AIProviderConfig) bool {
		return u != nil && *u == (sdk.AIProviderConfig{})
	}

	for _, tc := range []struct {
		label string
		body  string
	}{
		{"config omitted", `{}`},
		{"config null", `{"config": null}`},
	} {
		var w wrapper
		if err := json.Unmarshal([]byte(tc.body), &w); err != nil {
			check(tc.label, false, err.Error())
		} else {
			check(tc.label, w.Config == nil || noVariant(w.Config), "unexpected variant set")
		}
	}

	for _, tc := range []struct {
		label string
		body  string
	}{
		{"config {} (protobuf empty)", `{"config": {}}`},
		{`config {"type": ""} (protobuf default)`, `{"config": {"type": ""}}`},
	} {
		var w wrapper
		if err := json.Unmarshal([]byte(tc.body), &w); err != nil {
			check(tc.label, false, err.Error())
		} else {
			check(tc.label, noVariant(w.Config), "expected zero-value union")
		}
	}

	for _, tc := range []struct {
		label string
		body  string
		probe func(u *sdk.AIProviderConfig) bool
	}{
		{"known tag openrouter", `{"config": {"type": "openrouter"}}`, func(u *sdk.AIProviderConfig) bool { return u.OpenRouter != nil }},
		{"known tag openai", `{"config": {"type": "openai"}}`, func(u *sdk.AIProviderConfig) bool { return u.OpenAI != nil }},
		{"known tag openaiCompatible", `{"config": {"type": "openaiCompatible"}}`, func(u *sdk.AIProviderConfig) bool { return u.OpenAICompatible != nil }},
	} {
		var w wrapper
		if err := json.Unmarshal([]byte(tc.body), &w); err != nil {
			check(tc.label, false, err.Error())
		} else {
			check(tc.label, w.Config != nil && tc.probe(w.Config), "variant not selected")
		}
	}

	// A future variant must not prevent decoding adjacent items. Preserve
	// the JSON directly, including numbers that would lose precision as float64.
	const future = `{"type":"future","future":{"ids":[9007199254740993,null]},"extra":true}`
	input := []byte(`[{"config":` + future + `},{"config":{"type":"openai","openai":{}}}]`)
	var items []wrapper
	if err := json.Unmarshal(input, &items); err != nil {
		check("list with future variant", false, err.Error())
	} else if len(items) != 2 || items[0].Config == nil || items[1].Config == nil || items[1].Config.OpenAI == nil {
		check("list with future variant", false, "missing future or known variant")
	} else {
		clear(input)
		u := *items[0].Config
		tag, raw, ok := u.UnknownVariant()
		check("future variant retains its tag and JSON", ok && tag == "future" && string(raw) == future, string(raw))
		clear(raw)
		out, err := json.Marshal(u)
		check("future variant round-trips after caller mutates the returned copy", err == nil && string(out) == future, fmt.Sprintf("%s %v", out, err))

		conflict := u
		conflict.OpenAI = items[1].Config.OpenAI
		_, err = json.Marshal(conflict)
		check("known and future variants cannot both be set", err != nil && strings.Contains(err.Error(), "exactly one variant"), fmt.Sprint(err))

		err = json.Unmarshal([]byte(`{"type":"openrouter"}`), &u)
		_, _, ok = u.UnknownVariant()
		check("known variant clears future variant on reuse", err == nil && !ok && u.OpenRouter != nil, fmt.Sprint(err))
		err = json.Unmarshal([]byte(future), &u)
		_, _, ok = u.UnknownVariant()
		check("future variant clears known variant on reuse", err == nil && ok && u.OpenRouter == nil, fmt.Sprint(err))
		err = json.Unmarshal([]byte(`{}`), &u)
		check("unset clears future variant on reuse", err == nil && noVariant(&u), fmt.Sprint(err))
	}

	var u sdk.AIProviderConfig
	err := json.Unmarshal([]byte(`{"type":42}`), &u)
	check("non-string tag rejected", err != nil, "expected a type error")
	err = json.Unmarshal([]byte(`{"type":"openai","openai":42}`), &u)
	check("malformed known variant rejected", err != nil, "expected a type error")

	// Round-trip: a decoded zero-variant union must re-marshal (the CLI
	// re-encodes every response to print it) as the protobuf-unset {}.
	var rt wrapper
	if err := json.Unmarshal([]byte(`{"config": {}}`), &rt); err != nil {
		check("zero-variant union round-trips as {}", false, err.Error())
	} else if out, err := json.Marshal(rt); err != nil {
		check("zero-variant union round-trips as {}", false, err.Error())
	} else {
		check("zero-variant union round-trips as {}", strings.Contains(string(out), `"config":{}`), string(out))
	}

	// Endpoint-shaped fixture: a list page embedding a settings-less key.
	var page struct {
		Items []sdk.AIProviderKey `json:"items"`
	}
	fixture := `{"items": [{"metadata": {"id": "apk_1", "name": "anthropic"}, "spec": {"provider": "AI_PROVIDER_ANTHROPIC", "config": {}}}]}`
	if err := json.Unmarshal([]byte(fixture), &page); err != nil {
		check("ListAIProviderKeys-shaped page with empty config", false, err.Error())
	} else {
		check("ListAIProviderKeys-shaped page with empty config", len(page.Items) == 1, "item missing")
	}

	if failures > 0 {
		os.Exit(1)
	}
}
