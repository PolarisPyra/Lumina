=== FUN_14007a180 14007a180

undefined8 FUN_14007a180(longlong param_1,longlong *param_2,undefined8 param_3,char param_4)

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
  uVar3 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,
                        L"\' Created with Margrete v1.9.3-89c5cdc");
  FUN_1400589c0(uVar3);
  FUN_14007a2f0(param_1,param_4);
  if (param_4 != '\0') {
    uVar3 = FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
    uVar3 = FUN_1400589c0(uVar3);
    uVar3 = FUN_140058700(uVar3,L"\' Notes Section");
    FUN_1400589c0(uVar3);
  }
  *(undefined4 *)(param_1 + 0x20) = 0;
  FUN_14007b6c0(param_1,param_4,0);
  return 1;
}


