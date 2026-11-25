=== FUN_1400de740 1400de740

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400de740(longlong param_1,int param_2)

{
  int *piVar1;
  bool bVar2;
  char cVar3;
  int iVar4;
  undefined8 *****pppppuVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  uint uVar11;
  longlong lVar12;
  undefined4 uVar13;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined1 auStack_708 [32];
  undefined4 local_6e8;
  wchar_t *local_6e0;
  undefined8 local_6d8;
  undefined4 local_6d0;
  undefined4 local_6c8;
  uint local_6b8;
  longlong local_6b0;
  undefined8 *****local_6a8;
  undefined8 uStack_6a0;
  undefined8 local_698;
  undefined8 local_690;
  undefined8 *****local_688;
  undefined8 uStack_680;
  undefined8 local_678;
  ulonglong local_670;
  longlong local_668;
  longlong local_660;
  undefined8 local_658;
  undefined8 uStack_650;
  undefined8 local_648;
  undefined8 uStack_640;
  undefined8 local_638;
  undefined8 uStack_630;
  undefined8 *****local_628;
  undefined8 uStack_620;
  undefined8 local_618;
  ulonglong local_610;
  undefined8 *****local_608;
  undefined8 uStack_600;
  ulonglong local_5f8;
  ulonglong local_5f0;
  undefined8 *****local_5e8 [3];
  ulonglong local_5d0;
  undefined1 local_5c8 [1424];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_708;
  local_6b8 = 0;
  FUN_1400034a0(local_5e8,*(longlong *)(param_1 + 0xe8) + 0x198);
  local_688 = (undefined8 *****)0x0;
  uStack_680 = 0;
  local_678 = 0;
  local_670 = 0;
  FUN_140003b50(&local_688,&DAT_14034796c,0);
  local_6a8 = &local_688;
  if (7 < local_670) {
    local_6a8 = local_688;
  }
  uStack_6a0 = local_678;
  iVar4 = FUN_14000c660(local_5e8,&local_6a8);
  if (((iVar4 == 0) || (param_2 == 0x8085)) ||
     (*(char *)(*(longlong *)(param_1 + 0xe8) + 0x1b8) != '\0')) {
    bVar2 = true;
  }
  else {
    bVar2 = false;
  }
  uVar11 = 0x18;
  local_6b8 = 0x18;
  FUN_140002a40(&local_688);
  if (bVar2) {
    local_688 = (undefined8 *****)0x0;
    uStack_680 = 0;
    local_678 = 0;
    local_670 = 0;
    FUN_140003b50(&local_688,&DAT_14034796c,0);
    uVar11 = 0x78;
    local_6b8 = 0x78;
    local_6a8 = &local_688;
    if (7 < local_670) {
      local_6a8 = local_688;
    }
    uStack_6a0 = local_678;
    iVar4 = FUN_14000c660(local_5e8,&local_6a8);
    if (iVar4 == 0) {
      lVar12 = -1;
      do {
        lVar12 = lVar12 + 1;
      } while (*(short *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x48) + lVar12 * 2) != 0);
      local_658 = 0;
      uStack_650 = 0;
      local_648 = 0;
      uStack_640 = 0;
      FUN_140003b50(&local_658);
      local_6b8 = 0x1fa;
      local_6a8 = (undefined8 *****)0x0;
      uStack_6a0 = 0;
      local_698 = 0;
      local_690 = 0;
      FUN_140003b50(&local_6a8,&DAT_140393c10,3);
      uVar11 = 0x7fe;
      local_6b8 = 0x7fe;
      pppppuVar5 = (undefined8 *****)FUN_1400e7ab0(&local_658,&local_6a8);
    }
    else {
      pppppuVar5 = local_5e8;
    }
    FUN_1400034a0(&local_628,pppppuVar5);
    if ((uVar11 & 4) != 0) {
      uVar11 = uVar11 & 0xfffffffb;
      FUN_140002a40(&local_6a8);
    }
    if ((uVar11 & 2) != 0) {
      uVar11 = uVar11 & 0xfffffffd;
      FUN_140002a40(&local_658);
    }
    FUN_140002a40(&local_688);
    FUN_1402d2e00(local_5c8,0,0x590);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) {
      local_6d8 = 0;
    }
    else {
      local_6d8 = (**(code **)(*plVar6 + 0xe8))(plVar6);
    }
    pppppuVar5 = &local_628;
    if (7 < local_610) {
      pppppuVar5 = local_628;
    }
    local_6c8 = 1;
    local_6d0 = 0;
    local_6e0 = L"UMIGURI Chart (*.ugc)|*.ugc||";
    local_6e8 = 0x200006;
    uVar13 = FUN_1401298e8(local_5c8,0,&DAT_14034796c,pppppuVar5);
    local_660 = 0;
    FUN_1400c0ae0(uVar13,&local_660,0x17f);
    lVar12 = local_660;
    lVar7 = FUN_1401210a8(local_5c8);
    *(longlong *)(lVar7 + 0x58) = lVar12;
    lVar12 = FUN_14012a628(local_5c8);
    if (lVar12 != 1) {
      LOCK();
      piVar1 = (int *)(local_660 + -8);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        (**(code **)(**(longlong **)(local_660 + -0x18) + 8))();
      }
      FUN_140129d00(local_5c8);
      FUN_140002a40(&local_628);
      goto LAB_1400dedde;
    }
    plVar6 = (longlong *)FUN_14012a808(local_5c8,&local_6b0);
    lVar12 = -1;
    do {
      lVar12 = lVar12 + 1;
    } while (*(short *)(*plVar6 + lVar12 * 2) != 0);
    local_658 = 0;
    uStack_650 = 0;
    local_648 = 0;
    uStack_640 = 0;
    FUN_140003b50(&local_658);
    uVar11 = uVar11 | 0x1800;
    local_6b8 = uVar11;
    FUN_140003010(local_5e8,&local_658);
    FUN_140002a40(&local_658);
    LOCK();
    piVar1 = (int *)(local_6b0 + -8);
    iVar4 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar4 < 2) {
      (**(code **)(**(longlong **)(local_6b0 + -0x18) + 8))();
    }
    LOCK();
    piVar1 = (int *)(local_660 + -8);
    iVar4 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar4 < 2) {
      (**(code **)(**(longlong **)(local_660 + -0x18) + 8))();
    }
    FUN_140129d00(local_5c8);
    FUN_140002a40(&local_628);
  }
  uStack_600 = 0;
  local_5f8 = 0;
  local_5f0 = 0xf;
  local_608 = (undefined8 *****)0x0;
  cVar3 = FUN_1400d0640(*(undefined8 *)(param_1 + 0xe8),&local_608);
  if (cVar3 != '\0') {
    local_658 = 0;
    uStack_650 = 0;
    local_648 = 0;
    uStack_640 = 0;
    local_638 = 0;
    uStack_630 = 0;
    CStdioFile::CStdioFile((CStdioFile *)&local_658);
    pppppuVar5 = local_5e8;
    if (7 < local_5d0) {
      pppppuVar5 = local_5e8[0];
    }
    iVar4 = FUN_14012c3c8(&local_658,pppppuVar5,0x1001,0);
    if (iVar4 == 0) {
      plVar6 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Da,&local_6a8,0x181);
      plVar8 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Da_00,&local_668,0x160);
      local_660 = 0;
      if (*(longlong **)(*plVar8 + -0x18) == (longlong *)0x0) {
LAB_1400deb4b:
        plVar9 = (longlong *)FUN_140101490();
        plVar9 = (longlong *)(**(code **)(*plVar9 + 0x20))(plVar9);
      }
      else {
        plVar9 = (longlong *)(**(code **)(**(longlong **)(*plVar8 + -0x18) + 0x20))();
        if (plVar9 == (longlong *)0x0) goto LAB_1400deb4b;
      }
      if (plVar9 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_660 = (**(code **)(*plVar9 + 0x18))();
      local_660 = local_660 + 0x18;
      local_6b8 = uVar11 | 0x2000;
      local_6e8 = 2;
      FUN_140008be0(&local_660,*plVar8,*(undefined4 *)(*plVar8 + -0x10),&DAT_1403484c8);
      lVar12 = local_660;
      local_6b0 = 0;
      plVar8 = (longlong *)(local_660 + -0x18);
      if ((longlong *)*plVar8 == (longlong *)0x0) {
LAB_1400debc2:
        plVar9 = (longlong *)FUN_140101490();
        plVar9 = (longlong *)(**(code **)(*plVar9 + 0x20))(plVar9);
      }
      else {
        plVar9 = (longlong *)(**(code **)(*(longlong *)*plVar8 + 0x20))();
        if (plVar9 == (longlong *)0x0) goto LAB_1400debc2;
      }
      if (plVar9 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_6b0 = (**(code **)(*plVar9 + 0x18))();
      local_6b0 = local_6b0 + 0x18;
      local_6b8 = uVar11 | 0x6000;
      local_6e8 = *(undefined4 *)(*plVar6 + -0x10);
      FUN_140008be0(&local_6b0,lVar12,*(undefined4 *)(lVar12 + -0x10));
      lVar7 = local_6b0;
      FUN_140100198(local_6b0,0x80000010,0);
      LOCK();
      piVar1 = (int *)(lVar7 + -8);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        (**(code **)(**(longlong **)(lVar7 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(lVar12 + -8);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        (**(code **)(*(longlong *)*plVar8 + 8))((longlong *)*plVar8,plVar8);
      }
      LOCK();
      piVar1 = (int *)(local_668 + -8);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        (**(code **)(**(longlong **)(local_668 + -0x18) + 8))();
      }
      LOCK();
      pppppuVar5 = local_6a8 + -1;
      iVar4 = *(int *)pppppuVar5;
      *(int *)pppppuVar5 = *(int *)pppppuVar5 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        (*(code *)(*local_6a8[-3])[1])();
      }
      CStdioFile::Abort((CStdioFile *)&local_658);
    }
    else {
      pppppuVar5 = &local_608;
      if (0xf < local_5f0) {
        pppppuVar5 = local_608;
      }
      FUN_14012c8b8(&local_658,pppppuVar5,local_5f8 & 0xffffffff);
      FUN_14012c1c8(&local_658);
      *(undefined1 *)(*(longlong *)(param_1 + 0xe8) + 0x1b8) = 0;
      plVar6 = (longlong *)FUN_14012cd50(&local_658,&local_6a8);
      lVar12 = *(longlong *)(param_1 + 0xe8);
      lVar7 = -1;
      do {
        lVar7 = lVar7 + 1;
      } while (*(short *)(*plVar6 + lVar7 * 2) != 0);
      local_628 = (undefined8 *****)0x0;
      uStack_620 = 0;
      local_618 = 0;
      local_610 = 0;
      FUN_140003b50(&local_628);
      FUN_140003010(lVar12 + 0x198,&local_628);
      uVar13 = FUN_140002a40(&local_628);
      LOCK();
      pppppuVar5 = local_6a8 + -1;
      iVar4 = *(int *)pppppuVar5;
      *(int *)pppppuVar5 = *(int *)pppppuVar5 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        uVar13 = (*(code *)(*local_6a8[-3])[1])();
      }
      puVar10 = (undefined8 *)FUN_1400c0ae0(uVar13,&local_6a8,0x180);
      FUN_140100198(*puVar10,0x40,0);
      LOCK();
      pppppuVar5 = local_6a8 + -1;
      iVar4 = *(int *)pppppuVar5;
      *(int *)pppppuVar5 = *(int *)pppppuVar5 + -1;
      UNLOCK();
      if (iVar4 < 2) {
        (*(code *)(*local_6a8[-3])[1])();
      }
    }
    FUN_14012c04c(&local_658);
  }
  FUN_140003430(&local_608);
LAB_1400dedde:
  FUN_140002a40(local_5e8);
  return 1;
}


=== FUN_1400675e0 1400675e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400675e0(undefined8 param_1,undefined8 *param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong *local_40;
  undefined4 local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  plVar4 = (longlong *)param_2[1];
  for (plVar7 = (longlong *)*param_2; plVar7 != plVar4; plVar7 = plVar7 + 2) {
    iVar3 = *(int *)(*plVar7 + 0x38);
    if ((iVar3 < 0) || (0x10 < iVar3 + *(int *)(*plVar7 + 0x3c))) {
      local_38 = 0x16;
      if (plVar7[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar7[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_48 = *plVar7;
      local_40 = (longlong *)plVar7[1];
      plVar5 = *(longlong **)(param_3 + 8);
      if (plVar5 == *(longlong **)(param_3 + 0x10)) {
        FUN_140064950(param_3,plVar5,&local_48);
      }
      else {
        *plVar5 = 0;
        plVar5[1] = 0;
        if (local_40 != (longlong *)0x0) {
          LOCK();
          *(int *)(local_40 + 1) = (int)local_40[1] + 1;
          UNLOCK();
        }
        *plVar5 = local_48;
        plVar5[1] = (longlong)local_40;
        *(undefined4 *)(plVar5 + 2) = 0x16;
        *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x18;
      }
      plVar5 = local_40;
      if (local_40 != (longlong *)0x0) {
        LOCK();
        plVar2 = local_40 + 1;
        lVar6 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_40)(local_40);
          LOCK();
          piVar1 = (int *)((longlong)plVar5 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
    }
    FUN_1400675e0(param_1,*plVar7 + 0x58,param_3);
  }
  return;
}


=== FUN_140042f00 140042f00

undefined ** FUN_140042f00(void)

{
  return &PTR_s_CDialogTransScale_14034fd20;
}


=== FUN_140042f10 140042f10

undefined8 * FUN_140042f10(undefined8 *param_1,ulonglong param_2)

{
  *param_1 = CDialogTransScale::vftable;
  param_1[0x53] = CDarkSpinButtonCtrl::vftable;
  FUN_140102d4c();
  param_1[0x36] = CDarkEdit::vftable;
  FUN_140128dac();
  FUN_140004cf0(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x388);
  }
  return param_1;
}


=== FUN_140042ff0 140042ff0

undefined ** FUN_140042ff0(void)

{
  return &PTR_FUN_14034f9a8;
}


=== FUN_140043000 140043000

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140043000(longlong param_1)

{
  undefined1 auStack_58 [32];
  undefined1 local_38 [32];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  SendMessageW(*(HWND *)(param_1 + 0x2d8),0x46f,0xfffffffffffffc00,0x400);
  SendMessageW(*(HWND *)(param_1 + 0x2d8),0x471,0,(longlong)(int)*(float *)(param_1 + 0x1a8));
  FUN_140008b80(local_38,0x10,L"%.2f",(double)*(float *)(param_1 + 0x1a8));
  FUN_1400fee54(param_1 + 0x1b0,local_38);
  return 1;
}


=== FUN_1400430d0 1400430d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400430d0(longlong param_1)

{
  int *piVar1;
  short sVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  double dVar6;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  iVar5 = 0;
  local_18 = 0;
  plVar3 = (longlong *)FUN_140101490();
  if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar3 + 0x18))(plVar3);
  local_18 = local_18 + 0x18;
  FUN_1400f634c(param_1 + 0x1b0,&local_18);
  if (0 < *(int *)(local_18 + -0x10)) {
    lVar4 = 0;
    do {
      if ((lVar4 < 0) || (*(int *)(local_18 + -0x10) < iVar5)) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80070057);
      }
      sVar2 = *(short *)(local_18 + lVar4 * 2);
      if ((9 < (ushort)(sVar2 - 0x30U)) && (1 < (ushort)(sVar2 - 0x2dU))) {
        FUN_140100198(&DAT_14034f958,0x30,0);
        goto LAB_1400431c3;
      }
      iVar5 = iVar5 + 1;
      lVar4 = lVar4 + 1;
    } while (lVar4 < *(int *)(local_18 + -0x10));
  }
  dVar6 = (double)FUN_1402ad1bc();
  if (DAT_1403985f4 <= (float)dVar6) {
    *(float *)(param_1 + 0x1a8) = (float)dVar6;
    FUN_1400ffd50(param_1);
  }
  else {
    FUN_140100198(&DAT_14034f978,0x30,0);
  }
LAB_1400431c3:
  LOCK();
  piVar1 = (int *)(local_18 + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar5 < 2) {
    (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
  }
  return;
}


=== FUN_1400430d0 1400430d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400430d0(longlong param_1)

{
  int *piVar1;
  short sVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  double dVar6;
  undefined1 auStack_38 [32];
  longlong local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  iVar5 = 0;
  local_18 = 0;
  plVar3 = (longlong *)FUN_140101490();
  if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_18 = (**(code **)(*plVar3 + 0x18))(plVar3);
  local_18 = local_18 + 0x18;
  FUN_1400f634c(param_1 + 0x1b0,&local_18);
  if (0 < *(int *)(local_18 + -0x10)) {
    lVar4 = 0;
    do {
      if ((lVar4 < 0) || (*(int *)(local_18 + -0x10) < iVar5)) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80070057);
      }
      sVar2 = *(short *)(local_18 + lVar4 * 2);
      if ((9 < (ushort)(sVar2 - 0x30U)) && (1 < (ushort)(sVar2 - 0x2dU))) {
        FUN_140100198(&DAT_14034f958,0x30,0);
        goto LAB_1400431c3;
      }
      iVar5 = iVar5 + 1;
      lVar4 = lVar4 + 1;
    } while (lVar4 < *(int *)(local_18 + -0x10));
  }
  dVar6 = (double)FUN_1402ad1bc();
  if (DAT_1403985f4 <= (float)dVar6) {
    *(float *)(param_1 + 0x1a8) = (float)dVar6;
    FUN_1400ffd50(param_1);
  }
  else {
    FUN_140100198(&DAT_14034f978,0x30,0);
  }
LAB_1400431c3:
  LOCK();
  piVar1 = (int *)(local_18 + -8);
  iVar5 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar5 < 2) {
    (**(code **)(**(longlong **)(local_18 + -0x18) + 8))();
  }
  return;
}


=== FUN_1400432b0 1400432b0

undefined8 * FUN_1400432b0(undefined8 *param_1,undefined8 param_2)

{
  longlong lVar1;
  HICON pHVar2;
  
  FUN_140102524(param_1,0x227,param_2);
  *(undefined1 *)(param_1 + 0x2e) = 1;
  param_1[0x2f] = 0;
  param_1[0x30] = 0;
  param_1[0x31] = 0;
  *(undefined1 *)(param_1 + 0x32) = 1;
  param_1[0x33] = 0;
  param_1[0x34] = 0;
  *param_1 = CDialogUmiguriSync::vftable;
  param_1[0x35] = 0;
  param_1[0x36] = 0;
  param_1[0x37] = 0;
  param_1[0x38] = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x39));
  *(undefined ***)(param_1 + 0x39) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0x56) = 0;
  *(undefined2 *)((longlong)param_1 + 0x2b4) = 0x101;
  CWnd::CWnd((CWnd *)(param_1 + 0x57));
  *(undefined ***)(param_1 + 0x57) = CDarkStatic::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0x74));
  *(undefined ***)(param_1 + 0x74) = CDarkButton::vftable;
  *(undefined4 *)(param_1 + 0x91) = 0;
  *(undefined2 *)((longlong)param_1 + 0x48c) = 0x101;
  CWnd::CWnd((CWnd *)(param_1 + 0x92));
  *(undefined ***)(param_1 + 0x92) = CDarkStatic::vftable;
  CWnd::CWnd((CWnd *)(param_1 + 0xaf));
  *(undefined ***)(param_1 + 0xaf) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0xcc) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0xcd));
  *(undefined ***)(param_1 + 0xcd) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0xea) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0xeb));
  *(undefined ***)(param_1 + 0xeb) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x108) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x109));
  *(undefined ***)(param_1 + 0x109) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x126) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x127));
  *(undefined ***)(param_1 + 0x127) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x144) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x145));
  *(undefined ***)(param_1 + 0x145) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x162) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x163));
  *(undefined ***)(param_1 + 0x163) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x180) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x181));
  *(undefined ***)(param_1 + 0x181) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x19e) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x19f));
  *(undefined ***)(param_1 + 0x19f) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x1bc) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x1bd));
  *(undefined ***)(param_1 + 0x1bd) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x1da) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x1db));
  *(undefined ***)(param_1 + 0x1db) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x1f8) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x1f9));
  *(undefined ***)(param_1 + 0x1f9) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x216) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x217));
  *(undefined ***)(param_1 + 0x217) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x234) = 0;
  CWnd::CWnd((CWnd *)(param_1 + 0x235));
  *(undefined ***)(param_1 + 0x235) = CDarkComboBox::vftable;
  *(undefined1 *)(param_1 + 0x252) = 0;
  param_1[0x253] = 0;
  *(undefined1 *)(param_1 + 0x254) = 0;
  param_1[0x255] = 0;
  param_1[0x256] = 0;
  param_1[599] = 0;
  param_1[600] = 0;
  param_1[0x259] = 0;
  *(undefined4 *)(param_1 + 0x25a) = 0;
  *(undefined1 *)(param_1 + 0x25d) = 0;
  *(undefined1 *)(param_1 + 0x25e) = 1;
  param_1[0x25f] = 0;
  param_1[0x260] = 0;
  *(undefined1 *)(param_1 + 0x261) = 0;
  lVar1 = FUN_1401297ac();
  pHVar2 = LoadIconW(*(HINSTANCE *)(lVar1 + 0x18),(LPCWSTR)0x80);
  param_1[0x253] = pHVar2;
  return param_1;
}


