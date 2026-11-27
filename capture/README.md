# What we found in D:\Aimllama\aimllama.exe

aimllama.exe is a program for Windows, built for x86_64 (64-bit). It looks like it was made with Rust. Its internal names were removed (stripped), so most functions will have generated names.

Evidence ev_dcf039428e5469d32f058d0bfc43c4b41f1916beacd140da895f22aedad529f2.

```json
{
  "architecture": "x86_64",
  "bits": 64,
  "dotnet_arch": null,
  "entry_point": "0x1409d1864",
  "format": "pe",
  "format_name": "PE (Windows)",
  "kind": "executable",
  "libraries": [
    "ADVAPI32.dll",
    "GDI32.dll",
    "KERNEL32.dll",
    "SHELL32.dll",
    "USER32.dll",
    "VCRUNTIME140.dll",
    "XINPUT1_4.dll",
    "advapi32.dll",
    "api-ms-win-core-synch-l1-2-0.dll",
    "api-ms-win-crt-heap-l1-1-0.dll",
    "api-ms-win-crt-locale-l1-1-0.dll",
    "api-ms-win-crt-math-l1-1-0.dll",
    "api-ms-win-crt-runtime-l1-1-0.dll",
    "api-ms-win-crt-stdio-l1-1-0.dll",
    "api-ms-win-crt-string-l1-1-0.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "d3dcompiler_47.dll",
    "dwmapi.dll",
    "imm32.dll",
    "ntdll.dll",
    "ole32.dll",
    "oleaut32.dll",
    "opengl32.dll",
    "uxtheme.dll",
    "ws2_32.dll"
  ],
  "next_steps": [
    {
      "tool": "core_overview_show",
      "why": "a one-page summary: sections, imports, counts"
    },
    {
      "tool": "native_functions_list",
      "why": "every function we found"
    },
    {
      "tool": "native_strings_find",
      "why": "find text the program shows or uses"
    },
    {
      "tool": "native_function_study",
      "why": "a full dossier on one function (start with main or the entry point)"
    },
    {
      "tool": "core_feature_find",
      "why": "follow a word you see in the app to the code behind it"
    },
    {
      "tool": "native_pe_resources_list",
      "why": "icons, version information and the manifest"
    }
  ],
  "operating_system": "Windows",
  "plain_english": "aimllama.exe is a program for Windows, built for x86_64 (64-bit). It looks like it was made with Rust. Its internal names were removed (stripped), so most functions will have generated names.",
  "recommended_toolsets": [
    "core",
    "native",
    "formats"
  ],
  "stripped": true,
  "symbol_table_stripped": true,
  "toolchain_hints": [
    {
      "category": "language",
      "evidence": "Rust standard-library paths or panic text in the data",
      "id": "rust",
      "label": "Rust",
      "strength": "weak"
    },
    {
      "category": "compiler",
      "evidence": "Rich header",
      "id": "msvc",
      "label": "Microsoft Visual C++ toolchain",
      "strength": "strong"
    }
  ]
}
```

## Ghidra

Ghidra couldn't analyse D:\Aimllama\aimllama.exe (could not start Ghidra: Ghidra's analysis failed; see C:\Users\RianAnggara\AppData\Roaming\craft-anything\engines\ghidra-cache\ed7869ce32f9c393-f2dfab6faedc84f0.log), so decompiling uses the built-in decompiler.

## How it looks running

capture/window.png is a picture of its window 15 seconds after it started: match its layout, colours and proportions.
capture/ui-tree.json lists the controls in its windows at that moment, in order (role, title, identifier, value, position and size in pixels): use it for the names, order and placement of its menus, buttons and fields.
