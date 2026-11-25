=== 1400eaaa0 <no function>
=== 1400eaab0 <no function>
=== FUN_1400e63f0 1400e63f0

void FUN_1400e63f0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  
  plVar5 = (longlong *)**(longlong **)(param_1 + 0xf8);
  if (plVar5 != (longlong *)0x0) {
    if (*(char *)((longlong)*(longlong **)(param_1 + 0xf8) + 0x12) != '\0') {
      (**(code **)(*plVar5 + 0x98))();
    }
    plVar5 = (longlong *)**(longlong **)(param_1 + 0xf8);
    *(undefined1 *)(plVar5 + 0xe) = 0;
    (**(code **)(*plVar5 + 0x38))();
    puVar4 = *(undefined8 **)(param_1 + 0xf8);
    plVar5 = (longlong *)puVar4[1];
    *puVar4 = 0;
    puVar4[1] = 0;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar5 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
    FUN_1400cff60(*(undefined8 *)(param_1 + 0xe8));
    ReleaseCapture();
    FUN_1400f576c(param_1);
    plVar5 = (longlong *)FUN_14010423c();
    lVar6 = 0;
    if (plVar5 != (longlong *)0x0) {
      lVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    }
    (**(code **)(*(longlong *)(lVar6 + 0x7d20) + 0x748))();
    plVar5 = (longlong *)FUN_14010423c();
    lVar6 = 0;
    if (plVar5 != (longlong *)0x0) {
      lVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    }
    (**(code **)(*(longlong *)(lVar6 + 0x7450) + 0x740))();
    plVar5 = (longlong *)FUN_14010423c();
    uVar7 = 0;
    if (plVar5 != (longlong *)0x0) {
      uVar7 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    }
    uVar7 = FUN_1400e9a50(uVar7);
    FUN_140043d30(uVar7);
    if (*(uint *)(param_1 + 0x3e4) != 0) {
      KillTimer(*(HWND *)(param_1 + 0x40),(ulonglong)*(uint *)(param_1 + 0x3e4));
    }
    *(undefined4 *)(param_1 + 0x3e4) = 0;
  }
  return;
}


=== FUN_14000b250 14000b250

void FUN_14000b250(int *param_1)

{
  if (param_1[2] != 0) {
    BASS_ChannelSetAttribute(param_1[2],2,(float)DAT_1404066f4 / DAT_14039876c);
  }
  if (param_1[1] != 0) {
    BASS_ChannelSetAttribute(param_1[1],2,(float)DAT_1404066fc / DAT_14039876c);
  }
  if (*param_1 == 0) {
    return;
  }
                    /* WARNING: Could not recover jumptable at 0x00014000b2c6. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  BASS_ChannelSetAttribute(*param_1,2,(float)DAT_1404066f8 / DAT_14039876c);
  return;
}


=== FUN_14001b080 14001b080

undefined8 FUN_14001b080(longlong param_1,longlong param_2,int *param_3)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  
  iVar3 = *(int *)(param_2 + 0x20);
  iVar5 = 400;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
    iVar5 = 800;
  }
  if (iVar3 < (int)(iVar5 + 0x108U)) {
    iVar4 = iVar5;
    if (iVar3 < iVar5) {
      iVar4 = iVar3;
    }
    if (iVar4 + -0x80 < 0x65) {
      iVar5 = 100;
    }
    else {
      if (iVar3 < iVar5) {
        iVar5 = iVar3;
      }
      iVar5 = iVar5 + -0x80;
    }
    iVar4 = iVar3 / 2 - iVar5 / 2;
    param_3[4] = iVar4;
    param_3[6] = iVar4 + iVar5;
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
      param_3[2] = (iVar4 + iVar5) - iVar5 / 3;
      *param_3 = iVar5 / 3 + iVar4;
      goto LAB_14001b18f;
    }
  }
  else {
    iVar4 = (iVar3 / 2 - (iVar5 + 0x108U >> 1)) + 0x148;
    param_3[4] = iVar4;
    iVar3 = (iVar5 - 0x80U) + iVar4;
    param_3[6] = iVar3;
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
      uVar2 = (iVar5 - 0x80U) / 3;
      param_3[2] = iVar3 - uVar2;
      *param_3 = uVar2 + iVar4;
      goto LAB_14001b18f;
    }
  }
  *(undefined8 *)param_3 = *(undefined8 *)(param_3 + 4);
  *(undefined8 *)(param_3 + 2) = *(undefined8 *)(param_3 + 6);
LAB_14001b18f:
  param_3[1] = 0;
  param_3[5] = 0;
  iVar5 = 0xa0;
  iVar3 = *(int *)(param_2 + 0x24);
  param_3[8] = iVar4 + -0x148;
  param_3[10] = iVar4 + -0x58;
  param_3[3] = iVar3;
  param_3[7] = iVar3;
  param_3[9] = 0;
  param_3[0xb] = iVar3;
  if ((*(longlong *)(param_1 + 8) == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    iVar4 = 1;
  }
  else {
    iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x48);
    if (iVar1 == 1) {
      iVar4 = 2;
    }
    else if (iVar1 == 2) {
      iVar4 = 3;
    }
    else if (iVar1 == 3) {
      iVar4 = 4;
    }
    else if (iVar1 == 4) {
      iVar4 = 5;
    }
    else if (iVar1 == 5) {
      iVar4 = 10;
    }
    else if (iVar1 == 6) {
      iVar4 = 0x14;
    }
    else if (iVar1 == 7) {
      iVar4 = 0x28;
    }
    else if (iVar1 == 8) {
      iVar4 = 0x50;
    }
    else {
      iVar4 = 1;
      if (8 < iVar1) {
        iVar4 = 0xa0;
      }
    }
  }
  iVar4 = (iVar3 * 10) / iVar4;
  param_3[0xe] = iVar4;
  if (iVar4 < 10) {
    param_3[0xe] = 10;
    iVar4 = 10;
  }
  iVar3 = *(int *)(param_2 + 0x40);
  if (*(int *)(param_2 + 0x40) < 1) {
    iVar3 = 0;
  }
  if ((*(longlong *)(param_1 + 8) == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    iVar5 = 0x1e0;
  }
  else {
    iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x48);
    if (iVar1 == 1) {
      iVar5 = 0xf0;
    }
    else if (iVar1 != 2) {
      if (iVar1 == 3) {
        iVar5 = 0x78;
      }
      else if (iVar1 == 4) {
        iVar5 = 0x60;
      }
      else if (iVar1 == 5) {
        iVar5 = 0x30;
      }
      else if (iVar1 == 6) {
        iVar5 = 0x18;
      }
      else if (iVar1 == 7) {
        iVar5 = 0xc;
      }
      else if (iVar1 == 8) {
        iVar5 = 6;
      }
      else {
        iVar5 = 0x1e0;
        if (8 < iVar1) {
          iVar5 = 3;
        }
      }
    }
  }
  param_3[0xc] = iVar3 - iVar5;
  iVar4 = (iVar3 - iVar5) + iVar4;
  param_3[0xd] = iVar4;
  return CONCAT71((uint7)(uint3)((uint)iVar4 >> 8),1);
}


=== FUN_1400ea200 1400ea200

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ea200(void)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  int iVar3;
  longlong *plVar4;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  undefined8 *puStack_40;
  undefined8 local_38;
  undefined8 uStack_30;
  undefined8 local_28;
  undefined8 uStack_20;
  undefined8 local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_48 = 0;
  puStack_40 = (undefined8 *)0x0;
  local_38 = 0;
  uStack_30 = 0;
  local_28 = 0;
  uStack_20 = 0;
  local_18 = 0;
  CObList::CObList((CObList *)&local_48,10);
  iVar3 = FUN_14010b0d0(0x80fd,&local_48);
  plVar4 = (longlong *)0x0;
  puVar2 = puStack_40;
  if (0 < iVar3) {
    do {
      plVar4 = (longlong *)0x0;
      if (puVar2 == (undefined8 *)0x0) break;
      puVar1 = puVar2 + 2;
      puVar2 = (undefined8 *)*puVar2;
      plVar4 = (longlong *)FUN_1401338c4(&PTR_s_CMargreteToolbarSliderButton_1403f2dd0,*puVar1);
    } while ((plVar4 == (longlong *)0x0) || (*(char *)((longlong)plVar4 + 0xb9) == '\0'));
  }
  FUN_140145c2c(&local_48);
  if (plVar4 == (longlong *)0x0) {
    DAT_1404066e0 = 0x7fffffff;
  }
  else {
    DAT_1404066e0 = (**(code **)(*plVar4 + 0x1d0))(plVar4);
  }
  return;
}


