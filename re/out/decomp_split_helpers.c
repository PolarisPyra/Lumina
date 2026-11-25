=== FUN_140008910 140008910

undefined8 * FUN_140008910(undefined8 *param_1,undefined8 param_2,ulonglong param_3)

{
  longlong lVar1;
  undefined8 *puVar2;
  
  lVar1 = param_1[2];
  if ((ulonglong)(param_1[3] - lVar1) < param_3) {
    puVar2 = (undefined8 *)FUN_1400087b0(param_1,param_3,param_3,param_2,param_3);
    return puVar2;
  }
  param_1[2] = lVar1 + param_3;
  puVar2 = param_1;
  if (7 < (ulonglong)param_1[3]) {
    puVar2 = (undefined8 *)*param_1;
  }
  FUN_1402d2760((longlong)puVar2 + lVar1 * 2,param_2,param_3 * 2);
  *(undefined2 *)((longlong)puVar2 + (lVar1 + param_3) * 2) = 0;
  return param_1;
}


=== FUN_140059dd0 140059dd0

longlong * FUN_140059dd0(longlong *param_1,undefined8 *param_2,short param_3)

{
  int iVar1;
  longlong *plVar2;
  bool bVar3;
  char cVar4;
  short sVar5;
  uint uVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  uint uVar9;
  char *pcVar10;
  undefined1 local_60 [16];
  undefined1 local_50 [40];
  
  uVar9 = 0;
  bVar3 = false;
  plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar2 != (longlong *)0x0) {
    (**(code **)(*plVar2 + 8))();
  }
  cVar4 = FUN_14005a0f0(param_1);
  if (cVar4 != '\0') {
    param_2[2] = 0;
    puVar7 = param_2;
    if (7 < (ulonglong)param_2[3]) {
      puVar7 = (undefined8 *)*param_2;
    }
    *(undefined2 *)puVar7 = 0;
    plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
    if ((*(short **)plVar2[7] == (short *)0x0) || (*(int *)plVar2[10] < 1)) {
      sVar5 = (**(code **)(*plVar2 + 0x30))();
    }
    else {
      sVar5 = **(short **)plVar2[7];
    }
    while (sVar5 != -1) {
      if (sVar5 == param_3) {
        bVar3 = true;
        plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
        if (*(longlong *)plVar2[7] != 0) {
          iVar1 = *(int *)plVar2[10];
          if (0 < iVar1) {
            *(int *)plVar2[10] = iVar1 + -1;
            *(longlong *)plVar2[7] = *(longlong *)plVar2[7] + 2;
            goto LAB_140059ef1;
          }
        }
        (**(code **)(*plVar2 + 0x38))();
        goto LAB_140059ef1;
      }
      if (0x7ffffffffffffffd < (ulonglong)param_2[2]) {
        uVar9 = 2;
        goto LAB_140059ef1;
      }
      FUN_1400027d0(param_2,sVar5);
      bVar3 = true;
      sVar5 = FUN_14005a030(*(undefined8 *)
                             ((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1));
    }
    uVar9 = 1;
LAB_140059ef1:
    if (bVar3) goto LAB_140059f43;
  }
  uVar9 = uVar9 | 2;
LAB_140059f43:
  iVar1 = *(int *)(*param_1 + 4);
  uVar6 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar6 = 0;
  }
  uVar6 = uVar6 | uVar9 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar6;
  uVar6 = uVar6 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar6 == 0) {
    plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
    if (plVar2 != (longlong *)0x0) {
      (**(code **)(*plVar2 + 0x10))();
    }
    return param_1;
  }
  if ((uVar6 & 4) == 0) {
    pcVar10 = "ios_base::failbit set";
    if ((uVar6 & 2) == 0) {
      pcVar10 = "ios_base::eofbit set";
    }
  }
  else {
    pcVar10 = "ios_base::badbit set";
  }
  uVar8 = FUN_140038c40(local_60,1);
  FUN_140038a90(local_50,pcVar10,uVar8);
                    /* WARNING: Subroutine does not return */
  FUN_14029eaf4(local_50,&DAT_1403ea6f8);
}


