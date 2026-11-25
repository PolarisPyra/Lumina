// Decompile every function that references a symbol whose qualified name contains one of the
// given substrings: callers of a function (imported MFC methods included) or users of a label
// such as a vftable.
// Usage (headless): -postScript DecompileCallers.java <out-file> <substring1> <substring2> ...
// Writes "=== <symbol> <- <func> <entry>" sections followed by C pseudo-code.
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;

import java.io.PrintWriter;
import java.util.LinkedHashSet;
import java.util.Set;

public class DecompileCallers extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        Set<Function> done = new LinkedHashSet<>();
        try (PrintWriter out = new PrintWriter(args[0], "UTF-8")) {
            for (int i = 1; i < args.length; i++) {
                SymbolIterator it = currentProgram.getSymbolTable().getAllSymbols(true);
                while (it.hasNext()) {
                    Symbol s = it.next();
                    if (!s.getName(true).contains(args[i])) {
                        continue;
                    }
                    for (Reference r : getReferencesTo(s.getAddress())) {
                        Function f = getFunctionContaining(r.getFromAddress());
                        if (f == null || f.isThunk() || !done.add(f)) {
                            continue;
                        }
                        DecompileResults res = decomp.decompileFunction(f, 120, monitor);
                        out.println("=== " + s.getName(true) + " <- " + f.getName() + " " + f.getEntryPoint());
                        out.println(res.getDecompiledFunction() == null ? "<fail>" : res.getDecompiledFunction().getC());
                    }
                }
            }
        }
    }
}
