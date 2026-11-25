=== FUN_1400df9f0 1400df9f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400df9f0(longlong param_1,undefined4 param_2)

{
  int *piVar1;
  longlong lVar2;
  undefined4 uVar3;
  longlong *plVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  int iVar9;
  int *piVar10;
  double dVar11;
  undefined1 auVar12 [16];
  undefined1 auStack_bd8 [32];
  undefined4 local_bb8;
  wchar_t *local_bb0;
  undefined8 local_ba8;
  undefined4 local_ba0;
  undefined4 local_b98;
  longlong local_b88;
  longlong local_b80;
  longlong *plStack_b78;
  undefined **local_b68 [53];
  float local_9c0;
  undefined4 local_9bc;
  undefined **local_9b8 [29];
  undefined **local_8d0;
  undefined **local_8c8 [271];
  int *local_50;
  int *local_48;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_bd8;
  switch(param_2) {
  case 0x8054:
    FUN_1402d2e00(local_b68,0,0x388);
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      uVar5 = 0;
    }
    else {
      uVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    FUN_14003a980(local_b68,uVar5);
    lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    dVar11 = DAT_140398708;
    for (plVar4 = *(longlong **)(lVar6 + 0x358);
        (plVar4 != *(longlong **)(lVar6 + 0x360) &&
        (*(int *)(*plVar4 + 0x20) <= *(int *)(*(longlong *)(param_1 + 0xf8) + 0x28)));
        plVar4 = plVar4 + 2) {
      dVar11 = *(double *)(*plVar4 + 0x28);
    }
    local_9c0 = (float)dVar11;
    lVar6 = FUN_1400ff748(local_b68);
    if (lVar6 == 1) {
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar6 + 0x10) < 1) &&
         (*(longlong *)(lVar6 + 0x28) != *(longlong *)(lVar6 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar6 + 0x30) = *(undefined8 *)(lVar6 + 0x28);
      }
      *(int *)(lVar6 + 0x10) = *(int *)(lVar6 + 0x10) + 1;
      FUN_1400c7d40(*(undefined8 *)(param_1 + 0xe8),
                    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28),(double)local_9c0);
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar6 + 0x30) - *(longlong *)(lVar6 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    }
    local_b68[0] = CDialogInsertBPMEvent::vftable;
    goto LAB_1400dfb94;
  case 0x8058:
    FUN_1402d2e00(local_b68,0,0x388);
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      uVar5 = 0;
    }
    else {
      uVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    FUN_14003eea0(local_b68,uVar5);
    lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    auVar12._8_8_ = 0;
    auVar12._0_8_ = DAT_140398678;
    dVar11 = DAT_140398678;
    for (plVar4 = *(longlong **)(lVar6 + 0x340); plVar4 != *(longlong **)(lVar6 + 0x348);
        plVar4 = plVar4 + 2) {
      dVar11 = auVar12._0_8_;
      lVar7 = *plVar4;
      if (*(int *)(lVar7 + 0x24) == **(int **)(*(longlong *)(param_1 + 0xf8) + 0x130)) {
        if (*(int *)(*(longlong *)(param_1 + 0xf8) + 0x28) < *(int *)(lVar7 + 0x20)) break;
        auVar12._8_8_ = 0;
        auVar12._0_8_ = *(ulonglong *)(lVar7 + 0x28);
      }
      dVar11 = auVar12._0_8_;
    }
    local_9c0 = (float)dVar11;
    lVar6 = FUN_1400ff748(local_b68);
    if (lVar6 == 1) {
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar6 + 0x10) < 1) &&
         (*(longlong *)(lVar6 + 0x28) != *(longlong *)(lVar6 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar6 + 0x30) = *(undefined8 *)(lVar6 + 0x28);
      }
      *(int *)(lVar6 + 0x10) = *(int *)(lVar6 + 0x10) + 1;
      FUN_1400c8780(*(undefined8 *)(param_1 + 0xe8),
                    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28),(double)local_9c0,
                    DAT_1404066d4);
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar6 + 0x30) - *(longlong *)(lVar6 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    }
    local_b68[0] = CDialogInsertTimelineSpeedEvent::vftable;
    goto LAB_1400dfb94;
  case 0x805a:
    FUN_1402d2e00(local_b68,0,0x390);
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      uVar5 = 0;
    }
    else {
      uVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    FUN_140039d40(local_b68,uVar5);
    lVar6 = FUN_1400ff748(local_b68);
    if (lVar6 == 1) {
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar6 + 0x10) < 1) &&
         (*(longlong *)(lVar6 + 0x28) != *(longlong *)(lVar6 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar6 + 0x30) = *(undefined8 *)(lVar6 + 0x28);
      }
      *(int *)(lVar6 + 0x10) = *(int *)(lVar6 + 0x10) + 1;
      lVar6 = *(longlong *)(param_1 + 0xe8);
      uVar3 = FUN_140048d30(*(undefined8 *)(lVar6 + 0x180),
                            *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
      FUN_1400c80f0(lVar6,uVar3,local_9c0,local_9bc);
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar6 + 0x30) - *(longlong *)(lVar6 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    }
    local_b68[0] = CDialogInsertBeatEvent::vftable;
    local_8c8[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_8c8);
    local_9b8[0] = CDarkComboBox::vftable;
    FUN_140128d84(local_9b8);
    FUN_140004cf0(local_b68);
    break;
  case 0x80bc:
    lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(int *)(lVar6 + 0x10) < 1) && (*(longlong *)(lVar6 + 0x28) != *(longlong *)(lVar6 + 0x30))
       ) {
      FUN_140020260();
      *(undefined8 *)(lVar6 + 0x30) = *(undefined8 *)(lVar6 + 0x28);
    }
    *(int *)(lVar6 + 0x10) = *(int *)(lVar6 + 0x10) + 1;
    lVar6 = *(longlong *)(param_1 + 0xe8);
    uVar3 = FUN_140048d30(*(undefined8 *)(lVar6 + 0x180),
                          *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28));
    FUN_1400c9f00(lVar6,uVar3);
    lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(longlong *)(lVar6 + 0x30) - *(longlong *)(lVar6 + 0x28) >> 4 != 0) {
      FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    break;
  case 32999:
    FUN_1402d2e00(local_b68,0,0x388);
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      uVar5 = 0;
    }
    else {
      uVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    FUN_14003ce40(local_b68,uVar5);
    lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    dVar11 = DAT_140398678;
    for (plVar4 = *(longlong **)(lVar6 + 0x388);
        (plVar4 != *(longlong **)(lVar6 + 0x390) &&
        (*(int *)(*plVar4 + 0x20) <= *(int *)(*(longlong *)(param_1 + 0xf8) + 0x28)));
        plVar4 = plVar4 + 2) {
      dVar11 = *(double *)(*plVar4 + 0x28);
    }
    local_9c0 = (float)dVar11;
    lVar6 = FUN_1400ff748(local_b68);
    if (lVar6 == 1) {
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar6 + 0x10) < 1) &&
         (*(longlong *)(lVar6 + 0x28) != *(longlong *)(lVar6 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar6 + 0x30) = *(undefined8 *)(lVar6 + 0x28);
      }
      *(int *)(lVar6 + 0x10) = *(int *)(lVar6 + 0x10) + 1;
      FUN_1400c8b40(*(undefined8 *)(param_1 + 0xe8),
                    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28),(double)local_9c0);
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar6 + 0x30) - *(longlong *)(lVar6 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    }
    local_b68[0] = CDialogInsertNoteSpeedEvent::vftable;
LAB_1400dfb94:
    local_8d0 = CDarkSpinButtonCtrl::vftable;
    FUN_140102d4c(&local_8d0);
    local_9b8[0] = CDarkEdit::vftable;
    FUN_140128dac(local_9b8);
    FUN_140004cf0(local_b68);
    break;
  case 0x8111:
    FUN_1402d2e00(local_b68,0,0x590);
    plVar4 = (longlong *)FUN_14010423c();
    lVar6 = 0;
    if (plVar4 == (longlong *)0x0) {
      local_ba8 = 0;
    }
    else {
      local_ba8 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    local_b98 = 1;
    local_ba0 = 0;
    local_bb0 = L"Images|*.bmp;*.jpg;*.jpeg;*.gif;*.png;*.tif;*.tiff||";
    local_bb8 = 0x2200000;
    FUN_1401298e8(local_b68,1,&DAT_14034796c,&DAT_14034796c);
    lVar7 = FUN_14012a628(local_b68);
    if (lVar7 == 1) {
      local_b80 = 0;
      plStack_b78 = (longlong *)0x0;
      FUN_1400e7050(&local_b80);
      lVar2 = local_b80;
      lVar7 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      piVar10 = (int *)(lVar7 + 0x418);
      *piVar10 = *piVar10 + 1;
      *(undefined4 *)(local_b80 + 8) = *(undefined4 *)(lVar7 + 0x418);
      *(undefined4 *)(local_b80 + 0x20) = *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28);
      *(undefined4 *)(local_b80 + 0x24) = 0x780;
      plVar4 = (longlong *)FUN_14012a808(local_b68,&local_b88);
      lVar7 = -1;
      do {
        lVar7 = lVar7 + 1;
      } while (*(short *)(*plVar4 + lVar7 * 2) != 0);
      FUN_14000cf80(lVar2 + 0x28);
      LOCK();
      piVar10 = (int *)(local_b88 + -8);
      iVar9 = *piVar10;
      *piVar10 = *piVar10 + -1;
      UNLOCK();
      if (iVar9 < 2) {
        (**(code **)(**(longlong **)(local_b88 + -0x18) + 8))();
      }
      lVar7 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      plVar4 = *(longlong **)(lVar7 + 0x3c0);
      if (plVar4 == *(longlong **)(lVar7 + 0x3c8)) {
        FUN_1400209b0(lVar7 + 0x3b8,plVar4,&local_b80);
      }
      else {
        *plVar4 = 0;
        plVar4[1] = 0;
        if (plStack_b78 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_b78 + 1) = (int)plStack_b78[1] + 1;
          UNLOCK();
        }
        *plVar4 = lVar2;
        plVar4[1] = (longlong)plStack_b78;
        *(longlong *)(lVar7 + 0x3c0) = *(longlong *)(lVar7 + 0x3c0) + 0x10;
      }
      plVar4 = plStack_b78;
      FUN_1400f576c(param_1);
      plVar8 = (longlong *)FUN_14010423c();
      if (plVar8 != (longlong *)0x0) {
        lVar6 = (**(code **)(*plVar8 + 0xe8))(plVar8);
      }
      (**(code **)(*(longlong *)(lVar6 + 0x7d20) + 0x748))();
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar8 = plVar4 + 1;
        lVar6 = *plVar8;
        *(int *)plVar8 = (int)*plVar8 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar10 = (int *)((longlong)plVar4 + 0xc);
          iVar9 = *piVar10;
          *piVar10 = *piVar10 + -1;
          UNLOCK();
          if (iVar9 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
    }
    FUN_140129d00(local_b68);
    break;
  case 0x8122:
    FUN_1402d2e00(local_b68,0,0xb30);
    plVar4 = (longlong *)FUN_14010423c();
    if (plVar4 == (longlong *)0x0) {
      uVar5 = 0;
    }
    else {
      uVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
    }
    FUN_14003add0(local_b68,uVar5);
    lVar6 = FUN_1400ff748(local_b68);
    if (lVar6 == 1) {
      lVar6 = *(longlong *)(param_1 + 0xf8);
      if (*(longlong *)(lVar6 + 0xf0) != *(longlong *)(lVar6 + 0xf8)) {
        FUN_140020260();
        *(undefined8 *)(lVar6 + 0xf8) = *(undefined8 *)(lVar6 + 0xf0);
      }
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar6 + 0x10) < 1) &&
         (*(longlong *)(lVar6 + 0x28) != *(longlong *)(lVar6 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar6 + 0x30) = *(undefined8 *)(lVar6 + 0x28);
      }
      *(int *)(lVar6 + 0x10) = *(int *)(lVar6 + 0x10) + 1;
      for (piVar10 = local_50; piVar10 != local_48; piVar10 = piVar10 + 4) {
        iVar9 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x28) + *piVar10;
        FUN_1400c8780(*(undefined8 *)(param_1 + 0xe8),iVar9,*(undefined8 *)(piVar10 + 2),
                      DAT_1404066d4);
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
        plVar4 = *(longlong **)(lVar6 + 0x348);
        plVar8 = *(longlong **)(lVar6 + 0x340);
        if (plVar8 == plVar4) {
LAB_1400dfe9f:
          local_b80 = 0;
          plStack_b78 = (longlong *)0x0;
        }
        else {
          do {
            if ((DAT_1404066d4 == *(int *)(*plVar8 + 0x24)) && (iVar9 == *(int *)(*plVar8 + 0x20)))
            break;
            plVar8 = plVar8 + 2;
          } while (plVar8 != plVar4);
          if (plVar8 == plVar4) goto LAB_1400dfe9f;
          if (plVar8[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar8[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          local_b80 = *plVar8;
          plStack_b78 = (longlong *)plVar8[1];
        }
        lVar6 = *(longlong *)(param_1 + 0xf8);
        plVar4 = *(longlong **)(lVar6 + 0xf8);
        if (plVar4 == *(longlong **)(lVar6 + 0x100)) {
          FUN_1400209b0(lVar6 + 0xf0,plVar4,&local_b80);
        }
        else {
          *plVar4 = 0;
          plVar4[1] = 0;
          if (plStack_b78 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_b78 + 1) = (int)plStack_b78[1] + 1;
            UNLOCK();
          }
          *plVar4 = local_b80;
          plVar4[1] = (longlong)plStack_b78;
          *(longlong *)(lVar6 + 0xf8) = *(longlong *)(lVar6 + 0xf8) + 0x10;
        }
        plVar4 = plStack_b78;
        if (plStack_b78 != (longlong *)0x0) {
          LOCK();
          plVar8 = plStack_b78 + 1;
          lVar6 = *plVar8;
          *(int *)plVar8 = (int)*plVar8 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_b78)(plStack_b78);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar9 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar9 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar6 + 0x30) - *(longlong *)(lVar6 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
    }
    FUN_14003b020(local_b68);
  }
  return 1;
}


