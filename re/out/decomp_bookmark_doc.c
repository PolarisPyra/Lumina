=== FUN_1400ca710 1400ca710

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ca710(longlong param_1,longlong *param_2)

{
  undefined4 *puVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong *plVar10;
  undefined1 auStack_58 [32];
  longlong *local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar2 = *(longlong *)(param_1 + 0x180);
  plVar3 = *(longlong **)(lVar2 + 0x3e0);
  plVar8 = *(longlong **)(lVar2 + 0x3d8);
  local_38 = param_2;
  if (plVar8 != plVar3) {
    do {
      if ((*param_2 == *plVar8) && (param_2[1] == plVar8[1])) break;
      plVar8 = plVar8 + 8;
    } while (plVar8 != plVar3);
    plVar10 = plVar8;
    if (plVar8 != plVar3) {
      while (plVar7 = plVar10, plVar10 = plVar7 + 8, plVar10 != plVar3) {
        if ((*param_2 != *plVar10) || (param_2[1] != plVar7[9])) {
          uVar4 = *(undefined4 *)((longlong)plVar7 + 0x44);
          lVar9 = plVar7[9];
          uVar5 = *(undefined4 *)((longlong)plVar7 + 0x4c);
          *(int *)plVar8 = (int)*plVar10;
          *(undefined4 *)((longlong)plVar8 + 4) = uVar4;
          *(int *)(plVar8 + 1) = (int)lVar9;
          *(undefined4 *)((longlong)plVar8 + 0xc) = uVar5;
          *(int *)(plVar8 + 2) = (int)plVar7[10];
          FUN_140003010(plVar8 + 3,plVar7 + 0xb);
          *(int *)(plVar8 + 7) = (int)plVar7[0xf];
          plVar8 = plVar8 + 8;
        }
      }
      if (plVar8 != plVar3) {
        plVar10 = *(longlong **)(lVar2 + 0x3e0);
        if (plVar3 != plVar10) {
          lVar9 = (longlong)plVar3 - (longlong)plVar8;
          do {
            puVar1 = (undefined4 *)(lVar9 + (longlong)plVar8);
            uVar4 = puVar1[1];
            uVar5 = puVar1[2];
            uVar6 = puVar1[3];
            *(undefined4 *)plVar8 = *puVar1;
            *(undefined4 *)((longlong)plVar8 + 4) = uVar4;
            *(undefined4 *)(plVar8 + 1) = uVar5;
            *(undefined4 *)((longlong)plVar8 + 0xc) = uVar6;
            *(undefined4 *)(plVar8 + 2) = *(undefined4 *)((longlong)plVar8 + lVar9 + 0x10);
            FUN_140003010(plVar8 + 3,(longlong)plVar8 + lVar9 + 0x18);
            *(undefined4 *)(plVar8 + 7) = *(undefined4 *)((longlong)plVar8 + lVar9 + 0x38);
            plVar8 = plVar8 + 8;
          } while ((longlong *)(lVar9 + (longlong)plVar8) != plVar10);
        }
        plVar3 = *(longlong **)(lVar2 + 0x3e0);
        for (plVar10 = plVar8; plVar10 != plVar3; plVar10 = plVar10 + 8) {
          FUN_140002a40(plVar10 + 3);
        }
        *(longlong **)(lVar2 + 0x3e0) = plVar8;
      }
    }
  }
  *(undefined1 *)(*(longlong *)(param_1 + 400) + 0x1c) = 1;
  FUN_1400f0770(*(undefined8 *)(param_1 + 400));
  FUN_140002a40(param_2 + 3);
  return;
}


=== FUN_1400e2d10 1400e2d10

void FUN_1400e2d10(longlong param_1,undefined4 param_2)

{
  int iVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined8 uVar4;
  longlong lVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  undefined4 uVar9;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  undefined8 uStack_30;
  undefined8 local_28;
  undefined8 uStack_20;
  undefined8 local_18;
  undefined4 local_10;
  
  lVar5 = 0;
  local_18 = 0;
  lVar2 = *(longlong *)(param_1 + 0x110);
  local_10 = 0;
  iVar8 = 0;
  local_18._4_4_ = 0;
  local_48 = 0;
  uStack_40 = 0;
  local_38 = 0;
  uStack_30 = 0;
  local_28 = 0;
  uStack_20 = 0;
  if ((lVar2 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
    iVar7 = 0x1e0;
    iVar1 = 0x1e0;
    if (lVar2 == 0) goto LAB_1400e2e0e;
  }
  else {
    iVar1 = *(int *)(lVar2 + 0x48);
    if (iVar1 == 1) {
      iVar1 = 0xf0;
    }
    else if (iVar1 == 2) {
      iVar1 = 0xa0;
    }
    else if (iVar1 == 3) {
      iVar1 = 0x78;
    }
    else if (iVar1 == 4) {
      iVar1 = 0x60;
    }
    else if (iVar1 == 5) {
      iVar1 = 0x30;
    }
    else if (iVar1 == 6) {
      iVar1 = 0x18;
    }
    else if (iVar1 == 7) {
      iVar1 = 0xc;
    }
    else if (iVar1 == 8) {
      iVar1 = 6;
    }
    else if (iVar1 < 9) {
      iVar1 = 0x1e0;
    }
    else {
      iVar1 = 3;
    }
  }
  iVar7 = iVar1;
  if (*(longlong *)(param_1 + 0x128) != 0) {
    FUN_14001b080(0,lVar2,&local_48);
    iVar8 = (int)local_18;
  }
LAB_1400e2e0e:
  *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28) = param_2;
  iVar1 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x28);
  iVar6 = iVar1 - iVar7;
  if ((iVar6 <= iVar8) || (local_18._4_4_ <= iVar1 + iVar7)) {
    *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) = iVar6;
  }
  plVar3 = (longlong *)FUN_14010423c();
  if (plVar3 == (longlong *)0x0) {
    uVar4 = 0;
  }
  else {
    uVar4 = (**(code **)(*plVar3 + 0xe8))(plVar3);
  }
  uVar4 = FUN_1400e9a50(uVar4);
  uVar9 = FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0xe8) + 0x180),
                        *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
  FUN_140044120(uVar4,uVar9);
  FUN_1400f576c(param_1);
  plVar3 = (longlong *)FUN_14010423c();
  if (plVar3 != (longlong *)0x0) {
    lVar5 = (**(code **)(*plVar3 + 0xe8))(plVar3);
  }
                    /* WARNING: Could not recover jumptable at 0x0001400e2ec9. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)(lVar5 + 0x7d20) + 0x748))();
  return;
}


