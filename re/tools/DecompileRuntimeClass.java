// Decompile the functions that use an MFC class's CRuntimeClass and the class's virtual functions.
// Usage (headless): -postScript DecompileRuntimeClass.java <out-file> <class-name> <vtable-slots>
// Finds the CRuntimeClass whose name field points at <class-name>, decompiles every function that
// references it and its CreateObject function, then the first <vtable-slots> entries of the vtable
// that CreateObject stores, each headed by "=== slot <n> <offset> @ <func>".
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.symbol.Reference;

import java.io.PrintWriter;
import java.util.LinkedHashSet;
import java.util.Set;

public class DecompileRuntimeClass extends GhidraScript {
    private DecompInterface decomp;
    private PrintWriter out;

    private void emit(String head, Function f) {
        DecompileResults res = decomp.decompileFunction(f, 120, monitor);
        out.println("=== " + head + " @ " + f.getName() + " " + f.getEntryPoint());
        out.println(res.getDecompiledFunction() == null ? "<fail>" : res.getDecompiledFunction().getC());
    }

    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        String name = args[1];
        int slots = Integer.parseInt(args[2]);
        decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        out = new PrintWriter(args[0], "UTF-8");
        Address str = null;
        DataIterator it = currentProgram.getListing().getDefinedData(true);
        while (it.hasNext()) {
            Data d = it.next();
            if (name.equals(d.getValue())) {
                str = d.getAddress();
                break;
            }
        }
        if (str == null) {
            out.println("string not found");
            out.close();
            return;
        }
        Set<Function> done = new LinkedHashSet<>();
        for (Reference r : getReferencesTo(str)) {
            Address rc = r.getFromAddress();
            if (getFunctionContaining(rc) != null) {
                continue;
            }
            out.println("=== CRuntimeClass " + rc);
            Address create = toAddr(getLong(rc.add(0x18)));
            Function cf = getFunctionAt(create);
            if (cf != null && done.add(cf)) {
                emit("CreateObject", cf);
                // The vtable is the first data address the constructor stores.
                Address vt = null;
                for (Function g : new Function[] {cf}) {
                    for (Instruction ins : currentProgram.getListing().getInstructions(g.getBody(), true)) {
                        for (Reference ref : ins.getReferencesFrom()) {
                            Function callee = getFunctionAt(ref.getToAddress());
                            if (callee != null && done.add(callee)) {
                                emit("callee of CreateObject", callee);
                                for (Instruction ci : currentProgram.getListing().getInstructions(callee.getBody(), true)) {
                                    for (Reference cr : ci.getReferencesFrom()) {
                                        if (ci.getMnemonicString().equals("LEA") && getFunctionAt(cr.getToAddress()) == null
                                                && getFunctionAt(toAddr(getLong(cr.getToAddress()))) != null) {
                                            vt = cr.getToAddress();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if (vt != null) {
                    out.println("=== vtable " + vt);
                    for (int i = 0; i < slots; i++) {
                        Address fa = toAddr(getLong(vt.add(8L * i)));
                        Function f = getFunctionAt(fa);
                        out.println("slot " + i + " +0x" + Integer.toHexString(8 * i) + " " + fa + " " + (f == null ? "?" : f.getName()));
                    }
                }
            }
            for (Reference rr : getReferencesTo(rc)) {
                Function f = getFunctionContaining(rr.getFromAddress());
                if (f != null && done.add(f)) {
                    emit("uses " + rc, f);
                }
            }
        }
        out.close();
    }
}
