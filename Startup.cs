using System;
using System.Collections.Generic;
using System.Linq;

namespace tooldontstarvetogether2026;

public static class BuildInfo
{
    public const string Version = "b5h3-67a050";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// g56b-048f
