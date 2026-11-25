=== VERSION	3 @ FUN_140056390 140056390

undefined8 FUN_140056390(longlong param_1,longlong *param_2)

{
  uint uVar1;
  undefined8 *puVar2;
  undefined8 uVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined1 local_48 [16];
  undefined1 local_38 [48];
  
  if ((param_2 == (longlong *)0x0) || (*(longlong *)(param_1 + 8) == 0)) {
    return 0;
  }
  *(longlong **)(param_1 + 0x18) = param_2;
  lVar5 = (longlong)*(int *)(*param_2 + 4);
  uVar1 = 4;
  if (*(longlong *)(lVar5 + 0x48 + (longlong)param_2) != 0) {
    uVar1 = 0;
  }
  *(uint *)(lVar5 + 0x10 + (longlong)param_2) = uVar1;
  if ((*(uint *)(lVar5 + 0x14 + (longlong)param_2) & uVar1) != 0) {
    uVar3 = FUN_140038c40(local_48,1);
    FUN_140038a90(local_38,"ios_base::badbit set",uVar3);
                    /* WARNING: Subroutine does not return */
    FUN_14029eaf4(local_38,&DAT_1403ea6f8);
  }
  plVar4 = (longlong *)(*(longlong *)(param_1 + 0x18) + 0x10);
  *(uint *)((longlong)*(int *)(*plVar4 + 4) + 0x18 + (longlong)plVar4) =
       *(uint *)((longlong)*(int *)(*plVar4 + 4) + 0x18 + (longlong)plVar4) & 0xffffefff | 0x2000;
  puVar2 = (undefined8 *)FUN_1400f20cc(local_48,5);
  (*(code *)*puVar2)((longlong)*(int *)(*plVar4 + 4) + (longlong)plVar4,puVar2[1]);
  uVar3 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403512d8);
  FUN_1400589c0(uVar3);
  uVar3 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"VERSION\t3");
  FUN_1400589c0(uVar3);
  uVar3 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"FMTVER\t1");
  FUN_1400589c0(uVar3);
  uVar3 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"BEGIN\tHEADER");
  FUN_1400589c0(uVar3);
  FUN_140056510(param_1);
  uVar3 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"BEGIN\tNOTES");
  FUN_1400589c0(uVar3);
  FUN_140056750(param_1,0,0);
  return 1;
}


=== SPDMOD	 @ FUN_140056510 140056510

void FUN_140056510(longlong param_1)

{
  longlong *plVar1;
  undefined8 uVar2;
  longlong *plVar3;
  
  plVar1 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x378);
  for (plVar3 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x370); plVar3 != plVar1;
      plVar3 = plVar3 + 2) {
    if (-1 < *(int *)(*plVar3 + 0x20)) {
      uVar2 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"BEAT\t");
      uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x20));
      uVar2 = FUN_140058700(uVar2,&DAT_140351350);
      uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x24));
      uVar2 = FUN_140058700(uVar2,&DAT_140351350);
      uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x28));
      FUN_1400589c0(uVar2);
    }
  }
  plVar1 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x360);
  for (plVar3 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x358); plVar3 != plVar1;
      plVar3 = plVar3 + 2) {
    uVar2 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"BPM\t");
    uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x20));
    uVar2 = FUN_140058700(uVar2,&DAT_140351350);
    uVar2 = FUN_140056cf0(uVar2,*(undefined8 *)(*plVar3 + 0x28));
    FUN_1400589c0(uVar2);
  }
  plVar1 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x348);
  for (plVar3 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x340); plVar3 != plVar1;
      plVar3 = plVar3 + 2) {
    uVar2 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"TIL\t");
    uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x24));
    uVar2 = FUN_140058700(uVar2,&DAT_140351350);
    uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x20));
    uVar2 = FUN_140058700(uVar2,&DAT_140351350);
    uVar2 = FUN_140056cf0(uVar2,*(undefined8 *)(*plVar3 + 0x28));
    FUN_1400589c0(uVar2);
  }
  plVar1 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x390);
  for (plVar3 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x388); plVar3 != plVar1;
      plVar3 = plVar3 + 2) {
    uVar2 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"SPDMOD\t");
    uVar2 = FUN_140056f10(uVar2,*(undefined4 *)(*plVar3 + 0x20));
    uVar2 = FUN_140058700(uVar2,&DAT_140351350);
    uVar2 = FUN_140056cf0(uVar2,*(undefined8 *)(*plVar3 + 0x28));
    FUN_1400589c0(uVar2);
  }
  return;
}


