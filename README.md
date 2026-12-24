# Polyend Play/Play+ Project File Parser

This is a library for reading the information from a project directory
created by a
[Polyend Play](https://polyend.com/play/) or
[Polyend Play+](https://polyend.com/play-plus/) "groovebox".

> [!IMPORTANT]  
> **This is not an official Polyend project:**
> This is a third-party parser created through reverse-engineering the files
> created by a Polyend Play+ owned by the library's author. It's likely that
> some or all of this implementation is incorrect compared to the primary
> implementation in the firmware of these devices. This documentation uses the
> "Polyend" trademark and product names only for descriptive purposes.

This library focuses on exposing the raw data model encoded in the project
files with minimal additional abstraction. In particular, this does not
attempt to hide some interesting implementation details of the format,
though some of the apparent consequences of those details are described in
documentation.

The Play/Play+ project files all appear to use the Protocol Buffers wire
format, and therefore this library approximately follows the usual
backward- and forward-compatibility behaviors associated with that format,
such as silently ignoring unrecognized fields and returning default values
for fields that are not explicitly represented. However, it was primarily
tested with files created using Polyend Play+ firmware v1.3.0, and so files
created with other versions may not produce equivalent results.
